use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{Duration, Instant};

use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::Deserialize;
use serde_json::json;
use tracing::{info, warn};

/// Firebase Cloud Messaging HTTP v1. Push is best-effort: in-app polling and
/// the activity feed remain the source of truth.
pub struct Push {
    http: reqwest::Client,
    creds: Option<Creds>,
    cached_token: RwLock<Option<(String, Instant)>>,
}

#[derive(Clone)]
struct Creds {
    project_id: String,
    client_email: String,
    private_key: String,
}

#[derive(Deserialize)]
struct ServiceAccount {
    project_id: String,
    client_email: String,
    private_key: String,
}

impl Push {
    pub fn new(http: reqwest::Client, service_account_file: Option<&str>) -> Self {
        let raw = service_account_file
            .and_then(|path| std::fs::read_to_string(path).ok())
            .or_else(|| std::env::var("FCM_SERVICE_ACCOUNT_JSON").ok().map(|v| v.trim().to_string()).filter(|v| !v.is_empty()))
            .or_else(|| {
                std::env::var("FCM_SERVICE_ACCOUNT_BASE64").ok().and_then(|b| {
                    use base64::Engine;
                    base64::engine::general_purpose::STANDARD.decode(b.trim()).ok().and_then(|v| String::from_utf8(v).ok())
                })
            });
        let creds = raw.and_then(|raw| match serde_json::from_str::<ServiceAccount>(&raw) {
            Ok(account) => Some(Creds {
                project_id: account.project_id,
                client_email: account.client_email,
                private_key: account.private_key,
            }),
            Err(e) => {
                warn!(error = %e, "FCM service account is not valid JSON - push disabled");
                None
            }
        });
        if creds.is_some() {
            info!("push notifications enabled (FCM v1)");
        }
        Self { http, creds, cached_token: RwLock::new(None) }
    }

    pub fn is_enabled(&self) -> bool {
        self.creds.is_some()
    }

    pub async fn notify(
        &self,
        token: &str,
        title: &str,
        body: &str,
        data: HashMap<String, String>,
    ) -> anyhow::Result<()> {
        let Some(creds) = self.creds.clone() else {
            return Ok(());
        };
        let access = self.access_token(&creds).await?;
        let url = format!(
            "https://fcm.googleapis.com/v1/projects/{}/messages:send",
            creds.project_id
        );
        let payload = json!({
            "message": {
                "token": token,
                "notification": { "title": title, "body": body },
                "data": data,
                "android": {
                    "priority": "high",
                    "notification": { "channel_id": "kovapay_transactions", "sound": "default" }
                }
            }
        });
        let response = self
            .http
            .post(url)
            .bearer_auth(access)
            .json(&payload)
            .send()
            .await?;
        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            anyhow::bail!("FCM rejected message ({status}): {text}");
        }
        Ok(())
    }

    async fn access_token(&self, creds: &Creds) -> anyhow::Result<String> {
        if let Some((token, expires_at)) = self.cached_token.read().ok().and_then(|g| g.clone()) {
            if Instant::now() + Duration::from_secs(60) < expires_at {
                return Ok(token);
            }
        }

        let now = chrono::Utc::now().timestamp();
        let claims = json!({
            "iss": creds.client_email,
            "scope": "https://www.googleapis.com/auth/firebase.messaging",
            "aud": "https://oauth2.googleapis.com/token",
            "iat": now,
            "exp": now + 3600,
        });
        let key = EncodingKey::from_rsa_pem(creds.private_key.as_bytes())?;
        let assertion = encode(&Header::new(Algorithm::RS256), &claims, &key)?;

        #[derive(Deserialize)]
        struct TokenResponse {
            access_token: String,
            expires_in: u64,
        }

        let response: TokenResponse = self
            .http
            .post("https://oauth2.googleapis.com/token")
            .form(&[
                ("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"),
                ("assertion", &assertion),
            ])
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        if let Ok(mut guard) = self.cached_token.write() {
            *guard = Some((
                response.access_token.clone(),
                Instant::now() + Duration::from_secs(response.expires_in),
            ));
        }
        Ok(response.access_token)
    }
}
