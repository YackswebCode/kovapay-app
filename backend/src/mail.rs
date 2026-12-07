use lettre::message::{header::ContentType, Mailbox, Message};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Tokio1Executor};
use tracing::{info, warn};

use crate::config::SmtpConfig;

/// Transactional email for the 6-digit verification and password-reset codes.
/// Without SMTP configured the code is logged and surfaced to the caller as
/// `debug_code` so local development does not stall.
pub struct Mailer {
    transport: Option<(AsyncSmtpTransport<Tokio1Executor>, Mailbox)>,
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

    pub async fn send_otp(&self, to: &str, code: &str, purpose: &str, minutes: i64) {
        let (subject, lead) = match purpose {
            "reset" => (
                "Your KovaPay password reset code",
                "Use this code to reset your KovaPay password.",
            ),
            _ => (
                "Verify your KovaPay account",
                "Use this code to verify your email and finish creating your KovaPay account.",
            ),
        };
        let body = format!(
            "{lead}\n\n    {code}\n\nThis code expires in {minutes} minutes. \
             If you did not request it, you can ignore this email.\n\n\
             KovaPay — crypto in, naira out.\n"
        );
        if !self.dispatch(to, subject, body.clone()).await {
            warn!(email = %to, purpose, "SMTP not configured - verification code was not emailed");
        }
        info!(email = %to, purpose, "verification code issued");
    }

    pub async fn send_security_notice(&self, to: &str, subject: &str, body: String) {
        if !self.dispatch(to, subject, body).await {
            warn!(email = %to, "SMTP not configured - security notice was not emailed");
        }
    }

    async fn dispatch(&self, to: &str, subject: &str, body: String) -> bool {
        let Some((transport, from)) = &self.transport else {
            return false;
        };
        let Ok(recipient) = to.parse::<Mailbox>() else {
            warn!(email = %to, "invalid recipient address");
            return false;
        };
        let message = Message::builder()
            .from(from.clone())
            .to(recipient)
            .subject(subject)
            .header(ContentType::TEXT_PLAIN)
            .body(body);
        match message {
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
