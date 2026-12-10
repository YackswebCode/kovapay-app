use lettre::message::{header::ContentType, Mailbox, Message, MultiPart};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use tracing::{info, warn};

use crate::config::SmtpConfig;

/// Brand colours shared by every email, matched to the app theme.
const BG: &str = "#06110C";
const CARD: &str = "#0E1D15";
const BORDER: &str = "#1D3A2A";
const ACCENT: &str = "#3BE07B";
const HEADING: &str = "#F2FBF5";
const BODY: &str = "#A9C4B4";
const MUTED: &str = "#6F8C7C";

/// Transactional email for verification codes, reset codes and security alerts.
/// Without SMTP configured the code is logged and surfaced to the caller as
/// `debug_code` so local development does not stall.
pub struct Mailer {
    transport: Option<(AsyncSmtpTransport<Tokio1Executor>, Mailbox)>,
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// One reusable HTML shell so every email looks like the platform.
fn layout(heading: &str, intro: &str, block: &str, note: &str) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{heading}</title>
</head>
<body style="margin:0;padding:0;background:{BG};font-family:'Segoe UI',Roboto,Helvetica,Arial,sans-serif;">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="background:{BG};padding:32px 16px;">
<tr><td align="center">
<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="max-width:560px;background:{CARD};border:1px solid {BORDER};border-radius:20px;overflow:hidden;">
<tr><td style="padding:26px 28px 6px 28px;">
<div style="font-size:20px;font-weight:700;color:{ACCENT};letter-spacing:-.4px;">KovaPay</div>
<div style="font-size:11px;letter-spacing:.14em;text-transform:uppercase;color:{MUTED};margin-top:4px;">Crypto in · Naira out</div>
</td></tr>
<tr><td style="padding:10px 28px 0 28px;">
<h1 style="margin:0;font-size:23px;line-height:1.28;color:{HEADING};font-weight:700;">{heading}</h1>
<p style="margin:12px 0 0 0;font-size:14px;line-height:1.65;color:{BODY};">{intro}</p>
</td></tr>
<tr><td style="padding:22px 28px 4px 28px;">{block}</td></tr>
<tr><td style="padding:16px 28px 30px 28px;">
<p style="margin:0;font-size:12px;line-height:1.6;color:{MUTED};">{note}</p>
</td></tr>
<tr><td style="padding:18px 28px;border-top:1px solid {BORDER};background:#08160F;">
<p style="margin:0;font-size:11px;line-height:1.7;color:{MUTED};">
KovaPay · crypto in, naira out<br>
Need help? <a href="mailto:support@kovapay.online" style="color:{ACCENT};text-decoration:none;">support@kovapay.online</a>
</p>
</td></tr>
</table>
<p style="max-width:560px;margin:16px auto 0 auto;font-size:11px;line-height:1.6;color:{MUTED};text-align:center;">
This is an automated security email. Never share your code or PIN with anyone.
</p>
</td></tr>
</table>
</body>
</html>"#,
        BG = BG,
        CARD = CARD,
        BORDER = BORDER,
        ACCENT = ACCENT,
        HEADING = HEADING,
        BODY = BODY,
        MUTED = MUTED,
        heading = escape(heading),
        intro = escape(intro),
        block = block,
        note = escape(note),
    )
}

/// Big, letter-spaced code block used by verification and reset emails.
fn code_block(code: &str, caption: &str) -> String {
    format!(
        r#"<div style="background:#071710;border:1px solid {BORDER};border-radius:14px;padding:20px;text-align:center;">
<div style="font-size:11px;letter-spacing:.16em;text-transform:uppercase;color:{MUTED};margin-bottom:10px;">{caption}</div>
<div style="font-size:34px;font-weight:700;letter-spacing:10px;color:{ACCENT};font-family:'Courier New',monospace;">{code}</div>
</div>"#,
        BORDER = BORDER,
        MUTED = MUTED,
        ACCENT = ACCENT,
        caption = escape(caption),
        code = escape(code),
    )
}

/// Two-column detail rows (device, time, IP).
fn detail_rows(rows: &[(&str, &str)]) -> String {
    let mut out = String::from(
        r#"<table role="presentation" width="100%" cellpadding="0" cellspacing="0" style="border-collapse:collapse;">"#,
    );
    for (index, (label, value)) in rows.iter().enumerate() {
        let border = if index == 0 {
            String::new()
        } else {
            format!("border-top:1px solid {BORDER};")
        };
        out.push_str(&format!(
            r#"<tr>
<td style="padding:12px 0;font-size:13px;color:{MUTED};{border}">{label}</td>
<td style="padding:12px 0;font-size:13px;color:{HEADING};text-align:right;{border}">{value}</td>
</tr>"#,
            MUTED = MUTED,
            HEADING = HEADING,
            border = border,
            label = escape(label),
            value = escape(value),
        ));
    }
    out.push_str("</table>");
    out
}

impl Mailer {
    pub fn new(config: Option<&SmtpConfig>) -> Self {
        let transport = config.and_then(|cfg| {
            let from: Mailbox = cfg.from.parse().ok()?;
            let mut builder = if cfg.port == 465 || cfg.implicit_tls {
                AsyncSmtpTransport::<Tokio1Executor>::relay(&cfg.host).ok()?.port(cfg.port)
            } else {
                AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&cfg.host)
                    .ok()?
                    .port(cfg.port)
            };
            if let (Some(user), Some(pass)) = (cfg.username.clone(), cfg.password.clone()) {
                builder = builder.credentials(Credentials::new(user, pass));
            }
            Some((builder.build(), from))
        });
        Self { transport }
    }

    pub fn is_configured(&self) -> bool {
        self.transport.is_some()
    }

    pub async fn send_otp(&self, to: &str, code: &str, purpose: &str, minutes: i64) -> bool {
        let (subject, heading, intro, caption, note) = match purpose {
            "reset" => (
                "Your KovaPay password reset code",
                "Reset your password",
                "Enter this code in the KovaPay app to choose a new password.",
                "Your reset code",
                "This code works once and expires shortly. If you did not ask for a reset, ignore this email — your password stays the same.",
            ),
            "device" => (
                "KovaPay sign-in approval code",
                "Approve this sign-in",
                "Someone tried to sign in to your KovaPay account from a new device. We blocked it and sent you this code.",
                "Your approval code",
                "Only enter this code if it was you. If not, ignore this email and change your password.",
            ),
            _ => (
                "Verify your KovaPay account",
                "Verify your email",
                "Enter this code in the KovaPay app to finish creating your account.",
                "Your verification code",
                "This code works once and expires shortly. If you did not create a KovaPay account, ignore this email.",
            ),
        };
        let expiry = format!("This code expires in {minutes} minutes.");
        let block = format!(
            "{}<p style=\"margin:14px 0 0 0;font-size:12px;color:{MUTED};text-align:center;\">{expiry}</p>",
            code_block(code, caption),
            MUTED = MUTED,
        );
        let html = layout(heading, intro, &block, note);
        let text = format!(
            "{heading}\n\n{intro}\n\n    {code}\n\n{expiry}\n\n{note}\n\nKovaPay — crypto in, naira out.\n"
        );
        let delivered = self.dispatch(to, subject, text, Some(html)).await;
        if !delivered {
            warn!(email = %to, purpose, "SMTP delivery failed - verification code was not emailed");
        }
        info!(email = %to, purpose, "verification code issued");
        delivered
    }

    /// Used for password changes and other account notices that carry no code.
    pub async fn send_security_notice(&self, to: &str, subject: &str, body: String) -> bool {
        let html = layout(
            subject,
            &body,
            &detail_rows(&[("Account", to)]),
            "If this was not you, change your password now and contact support@kovapay.online.",
        );
        let text = format!("{subject}\n\n{body}\n\nIf this was not you, contact support@kovapay.online immediately.\n");
        let delivered = self.dispatch(to, subject, text, Some(html)).await;
        if !delivered {
            warn!(email = %to, "SMTP delivery failed - security notice was not emailed");
        }
        delivered
    }

    /// Sent when a sign-in from a new device is blocked.
    pub async fn send_device_alert(
        &self,
        to: &str,
        device: &str,
        ip: &str,
        when: &str,
        code: &str,
    ) -> bool {
        let subject = "A new device tried to sign in to KovaPay";
        let intro = "We blocked a sign-in to your KovaPay account because it came from a device that is not signed in. Your account and money are safe.";
        let block = format!(
            "{}{}<p style=\"margin:18px 0 0 0;font-size:12px;line-height:1.6;color:{MUTED};\">If this was you, enter the code above in the app to allow the new device. If it was not you, do nothing — the sign-in stays blocked. Change your password from Settings → Security as a precaution.</p>",
            detail_rows(&[("Device", device), ("Time", when), ("IP address", ip)]),
            code_block(code, "Approval code"),
            MUTED = MUTED,
        );
        let html = layout("New device sign-in blocked", intro, &block, "You are receiving this because a sign-in to your account was blocked.");
        let text = format!(
            "New device sign-in blocked\n\n{intro}\n\nDevice: {device}\nTime: {when}\nIP address: {ip}\n\nApproval code: {code}\n\nIf this was you, enter the code in the app. If not, do nothing.\n"
        );
        let delivered = self.dispatch(to, subject, text, Some(html)).await;
        if !delivered {
            warn!(email = %to, "SMTP delivery failed - new device alert was not emailed");
        }
        delivered
    }

    async fn dispatch(&self, to: &str, subject: &str, text: String, html: Option<String>) -> bool {
        let Some((transport, from)) = &self.transport else {
            return false;
        };
        let Ok(recipient) = to.parse::<Mailbox>() else {
            warn!(email = %to, "invalid recipient address");
            return false;
        };
        let builder = Message::builder().from(from.clone()).to(recipient).subject(subject);
        let body = match html {
            Some(html) => {
                let multipart = MultiPart::alternative()
                    .singlepart(
                        lettre::message::SinglePart::builder()
                            .header(ContentType::TEXT_PLAIN)
                            .body(text),
                    )
                    .singlepart(
                        lettre::message::SinglePart::builder()
                            .header(ContentType::TEXT_HTML)
                            .body(html),
                    );
                builder.multipart(multipart)
            }
            None => builder.header(ContentType::TEXT_PLAIN).body(text),
        };
        match body {
            Ok(email) => match transport.send(email).await {
                Ok(_) => true,
                Err(e) => {
                    warn!(error = %e, "SMTP delivery failed");
                    false
                }
            },
            Err(e) => {
                warn!(error = %e, "could not build email");
                false
            }
        }
    }
}

