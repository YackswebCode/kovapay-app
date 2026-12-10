use std::net::SocketAddr;

use anyhow::{bail, Context};

/// Which KovaPay environment freshly provisioned accounts are created in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KovaEnv {
    Sandbox,
    Live,
}

impl KovaEnv {
    pub fn as_str(self) -> &'static str {
        match self {
            KovaEnv::Sandbox => "sandbox",
            KovaEnv::Live => "live",
        }
    }

    pub fn base_url(self) -> &'static str {
        match self {
            KovaEnv::Sandbox => "https://sandbox.kovapay.online/api",
            KovaEnv::Live => "https://api.kovapay.online/api",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: Option<String>,
    pub password: Option<String>,
    pub from: String,
    pub implicit_tls: bool,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub database_url: String,
    pub bind: SocketAddr,
    pub public_base_url: String,
    /// HMAC key for session access tokens.
    pub jwt_secret: Vec<u8>,
    /// 32-byte AES-256-GCM key protecting stored KovaPay API keys.
    pub encryption_key: [u8; 32],
    pub access_ttl_secs: i64,
    pub refresh_ttl_secs: i64,
    pub txn_ttl_secs: i64,
    pub otp_ttl_secs: i64,
    pub otp_max_attempts: i32,
    pub pin_max_attempts: i32,
    pub pin_lock_secs: i64,
    pub kova_env: KovaEnv,
    pub kova_mock: bool,
    pub kova_webhook_secret: Option<String>,
    pub smtp: Option<SmtpConfig>,
    pub fcm_service_account: Option<String>,
    pub admin_token: Option<String>,
    pub cors_origins: Vec<String>,
}

fn env_opt(key: &str) -> Option<String> {
    std::env::var(key).ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty())
}

fn parse_hex32(key: &str) -> anyhow::Result<[u8; 32]> {
    let raw = env_opt(key).with_context(|| format!("{key} is required"))?;
    // Preferred form: exactly 64 hex chars (32 raw bytes).
    if raw.len() == 64 && raw.chars().all(|c| c.is_ascii_hexdigit()) {
        let bytes = hex::decode(&raw).with_context(|| format!("{key} must be hex"))?;
        let mut out = [0u8; 32];
        out.copy_from_slice(&bytes);
        return Ok(out);
    }
    // Hosted platforms generate random strings. Derive the 32 byte key from them
    // so a generated value still works, instead of refusing to start.
    if raw.len() < 16 {
        bail!("{key} must be 64 hex chars, or a random string of at least 16 chars");
    }
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(format!("kovapay:{key}:{raw}").as_bytes());
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    Ok(out)
}

impl Config {
    pub fn from_env() -> anyhow::Result<Self> {
        let bind: SocketAddr = env_opt("BIND_ADDR")
            .or_else(|| env_opt("PORT").map(|p| format!("0.0.0.0:{p}")))
            .unwrap_or_else(|| "127.0.0.1:8080".into())
            .parse()
            .context("BIND_ADDR/PORT must produce a valid socket address")?;

        let kova_env = match env_opt("KOVAPAY_ENV").unwrap_or_else(|| "sandbox".into()).as_str() {
            "live" => KovaEnv::Live,
            "sandbox" => KovaEnv::Sandbox,
            other => bail!("KOVAPAY_ENV must be 'sandbox' or 'live', got '{other}'"),
        };

        let smtp_host = env_opt("SMTP_HOST").or_else(|| env_opt("MAIL_HOST"));
        let smtp_from = env_opt("SMTP_FROM").or_else(|| env_opt("MAIL_FROM_ADDRESS"));
        let smtp = match (smtp_host, smtp_from) {
            (Some(host), Some(from)) => Some(SmtpConfig {
                host,
                port: env_opt("SMTP_PORT")
                    .or_else(|| env_opt("MAIL_PORT"))
                    .and_then(|p| p.parse().ok())
                    .unwrap_or(587),
                username: env_opt("SMTP_USERNAME").or_else(|| env_opt("MAIL_USERNAME")),
                password: env_opt("SMTP_PASSWORD").or_else(|| env_opt("MAIL_PASSWORD")),
                implicit_tls: env_opt("SMTP_IMPLICIT_TLS")
                    .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
                    .or_else(|| env_opt("MAIL_ENCRYPTION").map(|v| v.eq_ignore_ascii_case("ssl") || v.eq_ignore_ascii_case("smtps")))
                    .unwrap_or(false),
                from,
            }),
            _ => None,
        };

        Ok(Self {
            database_url: env_opt("DATABASE_URL")
                .context("DATABASE_URL is required")?,
            bind,
            public_base_url: env_opt("PUBLIC_BASE_URL")
                .unwrap_or_else(|| format!("http://{bind}")),
            jwt_secret: parse_hex32("APP_JWT_SECRET")?.to_vec(),
            encryption_key: parse_hex32("APP_ENCRYPTION_KEY")?,
            access_ttl_secs: 60 * 30,
            refresh_ttl_secs: 60 * 60 * 24 * 60,
            txn_ttl_secs: 60 * 5,
            otp_ttl_secs: 60 * 10,
            otp_max_attempts: 5,
            pin_max_attempts: 5,
            pin_lock_secs: 60 * 15,
            kova_env,
            kova_mock: env_opt("KOVAPAY_MOCK")
                .map(|v| v.eq_ignore_ascii_case("true") || v == "1")
                .unwrap_or(false),
            kova_webhook_secret: env_opt("KOVAPAY_WEBHOOK_SECRET"),
            smtp,
            fcm_service_account: env_opt("FCM_SERVICE_ACCOUNT_FILE"),
            admin_token: env_opt("ADMIN_TOKEN"),
            cors_origins: env_opt("CORS_ORIGINS")
                .map(|v| v.split(',').map(|s| s.trim().to_string()).collect())
                .unwrap_or_default(),
        })
    }
}
