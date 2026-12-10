use std::sync::RwLock;
use std::time::Duration;

use reqwest::{Client, Method};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::error::{ApiError, ErrorEnvelope};
use crate::models::*;
use crate::session::StoredSession;

#[derive(Debug, Clone)]
struct Tokens {
    access: String,
    refresh: String,
}

#[derive(Debug, Clone)]
pub struct DeviceInfo {
    pub name: String,
    pub platform: String,
    /// Stable per-install id (see `Preferences::device_id`).
    pub id: String,
}

impl Default for DeviceInfo {
    fn default() -> Self {
        Self { name: "KovaPay Android".into(), platform: "android".into(), id: String::new() }
    }
}

impl DeviceInfo {
    pub fn with_install_id(mut self, id: impl Into<String>) -> Self {
        self.id = id.into();
        self
    }

    fn json(&self) -> Value {
        json!({ "name": self.name, "platform": self.platform, "id": self.id })
    }
}

/// Async client for the KovaPay mobile backend.
///
/// Sessions are held in memory and, optionally, persisted by the host so the app
/// can reopen straight into its lock screen. Access tokens are refreshed once on
/// a 401 before the UI is asked to sign in again.
pub struct Api {
    base: String,
    http: Client,
    tokens: RwLock<Option<Tokens>>,
}

impl Api {
    pub fn new(base: impl Into<String>) -> Self {
        let http = Client::builder()
            .timeout(Duration::from_secs(90))
            .connect_timeout(Duration::from_secs(30))
            .user_agent("KovaPay-Mobile/1.0 (Android)")
            .build()
            .unwrap_or_default();
        Self {
            base: base.into().trim_end_matches('/').to_string(),
            http,
            tokens: RwLock::new(None),
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    pub fn has_session(&self) -> bool {
        self.tokens.read().map(|g| g.is_some()).unwrap_or(false)
    }

    pub fn set_tokens(&self, access: impl Into<String>, refresh: impl Into<String>) {
        if let Ok(mut guard) = self.tokens.write() {
            *guard = Some(Tokens { access: access.into(), refresh: refresh.into() });
        }
    }

    pub fn clear_tokens(&self) {
        if let Ok(mut guard) = self.tokens.write() {
            *guard = None;
        }
    }

    pub fn restore(&self, session: &StoredSession) {
        self.set_tokens(session.access_token.clone(), session.refresh_token.clone());
    }

    pub fn stored(&self) -> Option<StoredSession> {
        self.tokens.read().ok().and_then(|guard| {
            guard.as_ref().map(|t| StoredSession {
                access_token: t.access.clone(),
                refresh_token: t.refresh.clone(),
                api_base: self.base.clone(),
            })
        })
    }

    fn access(&self) -> Option<String> {
        self.tokens.read().ok().and_then(|g| g.as_ref().map(|t| t.access.clone()))
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    async fn send(
        &self,
        method: Method,
        path: &str,
        body: Option<Value>,
        headers: Vec<(&'static str, String)>,
        auth: bool,
    ) -> Result<Value, ApiError> {
        let mut retried = false;
        loop {
            let access = if auth {
                Some(self.access().ok_or(ApiError::NoSession)?)
            } else {
                None
            };
            let mut request = self
                .http
                .request(method.clone(), self.url(path))
                .header(reqwest::header::ACCEPT, "application/json");
            if let Some(access) = &access {
                request = request.bearer_auth(access);
            }
            for (name, value) in &headers {
                request = request.header(*name, value);
            }
            if let Some(body) = &body {
                request = request.json(body);
            }

            let response = request.send().await.map_err(map_transport)?;
            let status = response.status();
            let text = response.text().await.map_err(map_transport)?;

            if status.is_success() {
                if text.trim().is_empty() {
                    return Ok(Value::Null);
                }
                return serde_json::from_str(&text).map_err(|_| ApiError::Decode);
            }

            if status == reqwest::StatusCode::UNAUTHORIZED && auth && !retried {
                retried = true;
                if self.refresh().await.is_ok() {
                    continue;
                }
                self.clear_tokens();
                return Err(ApiError::NoSession);
            }

            return Err(decode_error(status.as_u16(), &text));
        }
    }

    async fn refresh(&self) -> Result<(), ApiError> {
        let refresh = self
            .tokens
            .read()
            .ok()
            .and_then(|g| g.as_ref().map(|t| t.refresh.clone()))
            .ok_or(ApiError::NoSession)?;

        let response = self
            .http
            .post(self.url("/v1/auth/refresh"))
            .json(&json!({ "refresh_token": refresh }))
            .send()
            .await
            .map_err(map_transport)?;
        if !response.status().is_success() {
            return Err(ApiError::NoSession);
        }
        let bundle: TokenBundle = response.json().await.map_err(|_| ApiError::Decode)?;
        self.set_tokens(bundle.access_token, bundle.refresh_token);
        Ok(())
    }

    // ─── Auth ───────────────────────────────────────────────────────────────

    pub async fn register(
        &self,
        full_name: &str,
        email: &str,
        password: &str,
        phone_number: Option<String>,
        device: DeviceInfo,
    ) -> Result<RegisterResponse, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/auth/register",
                Some(json!({
                    "full_name": full_name,
                    "email": email,
                    "password": password,
                    "phone_number": phone_number,
                    "device": device.json(),
                })),
                vec![],
                false,
            )
            .await?;
        decode(value)
    }

    pub async fn verify_email(&self, email: &str, code: &str, device: DeviceInfo) -> Result<TokenBundle, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/auth/verify-email",
                Some(json!({
                    "email": email,
                    "code": code,
                    "device": device.json(),
                })),
                vec![],
                false,
            )
            .await?;
        let bundle: TokenBundle = decode(value)?;
        self.set_tokens(&bundle.access_token, &bundle.refresh_token);
        Ok(bundle)
    }

    pub async fn resend_otp(&self, email: &str, purpose: &str) -> Result<OtpIssued, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/auth/resend-otp",
                Some(json!({ "email": email, "purpose": purpose })),
                vec![],
                false,
            )
            .await?;
        decode(value)
    }

    pub async fn login(
        &self,
        email: &str,
        password: &str,
        device: DeviceInfo,
        device_code: Option<&str>,
    ) -> Result<TokenBundle, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/auth/login",
                Some(json!({
                    "email": email,
                    "password": password,
                    "device": device.json(),
                    "device_code": device_code,
                })),
                vec![],
                false,
            )
            .await?;
        let bundle: TokenBundle = decode(value)?;
        self.set_tokens(&bundle.access_token, &bundle.refresh_token);
        Ok(bundle)
    }

    pub async fn logout(&self, all_devices: bool) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/auth/logout",
            Some(json!({ "all_devices": all_devices })),
            vec![],
            true,
        )
        .await?;
        self.clear_tokens();
        Ok(())
    }

    pub async fn set_pin(&self, pin: &str, current_pin: Option<&str>) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/auth/pin",
            Some(json!({ "pin": pin, "current_pin": current_pin })),
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    /// Exchanges the 4-digit PIN for a single-use transaction approval.
    pub async fn approve_with_pin(&self, pin: &str) -> Result<Approval, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/auth/pin/verify",
                Some(json!({ "pin": pin })),
                vec![],
                true,
            )
            .await?;
        decode(value)
    }

    pub async fn change_pin(&self, current_pin: &str, new_pin: &str) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/auth/pin/change",
            Some(json!({ "current_pin": current_pin, "new_pin": new_pin })),
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn forgot_password(&self, email: &str) -> Result<OtpIssued, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/auth/password/forgot",
                Some(json!({ "email": email })),
                vec![],
                false,
            )
            .await?;
        decode(value)
    }

    pub async fn reset_password(&self, email: &str, code: &str, new_password: &str) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/auth/password/reset",
            Some(json!({ "email": email, "code": code, "new_password": new_password })),
            vec![],
            false,
        )
        .await?;
        self.clear_tokens();
        Ok(())
    }

    pub async fn change_password(
        &self,
        current_password: &str,
        new_password: &str,
        pin: &str,
    ) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/auth/password/change",
            Some(json!({
                "current_password": current_password,
                "new_password": new_password,
                "pin": pin,
            })),
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    // ─── Account ────────────────────────────────────────────────────────────

    pub async fn profile(&self) -> Result<Profile, ApiError> {
        decode(self.send(Method::GET, "/v1/me", None, vec![], true).await?)
    }

    pub async fn security(&self) -> Result<SecurityOverview, ApiError> {
        decode(self.send(Method::GET, "/v1/me/security", None, vec![], true).await?)
    }

    pub async fn revoke_session(&self, session_id: &str) -> Result<(), ApiError> {
        self.send(
            Method::DELETE,
            &format!("/v1/me/sessions/{session_id}"),
            None,
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn register_device(&self, push_token: &str, platform: &str, app_version: &str) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/me/device",
            Some(json!({
                "push_token": push_token,
                "platform": platform,
                "app_version": app_version,
            })),
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn close_account(
        &self,
        password: &str,
        pin: &str,
        reason: Option<&str>,
    ) -> Result<CloseAccountResult, ApiError> {
        let value = self
            .send(
                Method::DELETE,
                "/v1/me",
                Some(json!({ "password": password, "pin": pin, "reason": reason })),
                vec![],
                true,
            )
            .await?;
        self.clear_tokens();
        decode(value)
    }

    // ─── Identity ───────────────────────────────────────────────────────────

    pub async fn kyc_status(&self) -> Result<KycStatus, ApiError> {
        decode(self.send(Method::GET, "/v1/kyc", None, vec![], true).await?)
    }

    /// Adds a BVN or NIN after the account is already verified. The provider
    /// needs a BVN to open naira and USD accounts.
    pub async fn add_identity(&self, id_type: &str, id_number: &str) -> Result<KycStatus, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/kyc/identities",
                Some(json!({
                    "id_type": id_type,
                    "id_number": id_number,
                    "verification_consent": true,
                })),
                vec![],
                true,
            )
            .await?;
        decode(value)
    }

    // ─── Notifications ──────────────────────────────────────────────────────

    pub async fn notifications(&self, limit: u32, offset: u32) -> Result<NotificationPage, ApiError> {
        decode(
            self.send(
                Method::GET,
                &format!("/v1/notifications?limit={limit}&offset={offset}"),
                None,
                vec![],
                true,
            )
            .await?,
        )
    }

    pub async fn mark_notification_read(&self, id: &str) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            &format!("/v1/notifications/{id}/read"),
            None,
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn mark_all_notifications_read(&self) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/notifications/read-all",
            None,
            vec![],
            true,
        )
        .await?;
        Ok(())
    }

    pub async fn verify_kyc(
        &self,
        id_type: &str,
        id_number: &str,
        first_name: Option<String>,
        last_name: Option<String>,
        date_of_birth: Option<String>,
    ) -> Result<KycStatus, ApiError> {
        let value = self
            .send(
                Method::POST,
                "/v1/kyc/verify",
                Some(json!({
                    "id_type": id_type,
                    "id_number": id_number,
                    "first_name": first_name,
                    "last_name": last_name,
                    "date_of_birth": date_of_birth,
                    "verification_consent": true,
                })),
                vec![],
                true,
            )
            .await?;
        decode(value)
    }

    // ─── Wallets ────────────────────────────────────────────────────────────

    pub async fn catalog(&self) -> Result<Catalog, ApiError> {
        decode(self.send(Method::GET, "/v1/catalog", None, vec![], false).await?)
    }

    pub async fn wallets(&self) -> Result<Vec<Wallet>, ApiError> {
        #[derive(Deserialize)]
        struct Envelope {
            #[serde(default)]
            wallets: Vec<Wallet>,
        }
        let envelope: Envelope = decode(self.send(Method::GET, "/v1/wallets", None, vec![], true).await?)?;
        Ok(envelope.wallets)
    }

    pub async fn create_wallet(
        &self,
        network: &str,
        asset: Option<&str>,
        label: Option<&str>,
        auto_convert: bool,
    ) -> Result<Wallet, ApiError> {
        #[derive(Deserialize)]
        struct Envelope {
            wallet: Option<Wallet>,
            #[serde(default)]
            created: bool,
            #[serde(default)]
            message: Option<String>,
        }
        let envelope: Envelope = decode(
            self.send(
                Method::POST,
                "/v1/wallets",
                Some(json!({
                    "network": network,
                    "asset": asset,
                    "label": label,
                    "auto_convert": auto_convert,
                })),
                vec![],
                true,
            )
            .await?,
        )?;
        if let Some(wallet) = envelope.wallet {
            return Ok(wallet);
        }
        if envelope.created {
            // Creation accepted upstream but local cache not ready yet.
            return Err(ApiError::from_parts(
                202,
                "wallet_pending",
                envelope
                    .message
                    .unwrap_or_else(|| "Wallet created. Refreshing your wallet list.".to_string()),
            ));
        }
        Err(ApiError::Decode)
    }

    pub async fn delete_wallet(&self, wallet_id: &str) -> Result<(), ApiError> {
        self.send(Method::DELETE, &format!("/v1/wallets/{wallet_id}"), None, vec![], true)
            .await?;
        Ok(())
    }

    pub async fn wallet_balance(&self, wallet_id: &str) -> Result<WalletBalance, ApiError> {
        decode(
            self.send(Method::GET, &format!("/v1/wallets/{wallet_id}/balance"), None, vec![], true)
                .await?,
        )
    }

    // ─── Money ──────────────────────────────────────────────────────────────

    pub async fn dashboard(&self) -> Result<Dashboard, ApiError> {
        decode(self.send(Method::GET, "/v1/dashboard", None, vec![], true).await?)
    }

    pub async fn transactions(&self, limit: u32, offset: u32) -> Result<TransactionPage, ApiError> {
        decode(
            self.send(
                Method::GET,
                &format!("/v1/transactions?limit={limit}&offset={offset}"),
                None,
                vec![],
                true,
            )
            .await?,
        )
    }

    pub async fn quote(&self, asset: &str, amount: &str) -> Result<Quote, ApiError> {
        decode(
            self.send(
                Method::GET,
                &format!("/v1/crypto/quote?asset={asset}&amount={amount}&to=NGN"),
                None,
                vec![],
                true,
            )
            .await?,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn send_crypto(
        &self,
        network: &str,
        asset: &str,
        destination: &str,
        amount: &str,
        note: Option<&str>,
        transaction_token: &str,
    ) -> Result<SendOutcome, ApiError> {
        decode(
            self.send(
                Method::POST,
                "/v1/crypto/send",
                Some(json!({
                    "network": network,
                    "asset": asset,
                    "destination_address": destination,
                    "amount": amount,
                    "note": note,
                })),
                vec![
                    ("idempotency-key", Uuid::new_v4().to_string()),
                    ("x-transaction-token", transaction_token.to_string()),
                ],
                true,
            )
            .await?,
        )
    }

    pub async fn virtual_accounts(&self) -> Result<Vec<VirtualAccount>, ApiError> {
        #[derive(Deserialize)]
        struct Envelope {
            #[serde(default)]
            virtual_accounts: Vec<VirtualAccount>,
        }
        let envelope: Envelope = decode(
            self.send(Method::GET, "/v1/virtual-accounts", None, vec![], true).await?,
        )?;
        Ok(envelope.virtual_accounts)
    }

    pub async fn create_virtual_account(
        &self,
        currency: &str,
        account_holder_reference: Option<&str>,
    ) -> Result<VirtualAccount, ApiError> {
        #[derive(Deserialize)]
        struct Envelope {
            virtual_account: VirtualAccount,
        }
        let envelope: Envelope = decode(
            self.send(
                Method::POST,
                "/v1/virtual-accounts",
                Some(json!({
                    "currency": currency,
                    "account_holder_reference": account_holder_reference,
                })),
                vec![],
                true,
            )
            .await?,
        )?;
        Ok(envelope.virtual_account)
    }

    pub async fn banks(&self) -> Result<Vec<Bank>, ApiError> {
        #[derive(Deserialize)]
        struct Envelope {
            #[serde(default)]
            banks: Vec<Bank>,
        }
        let envelope: Envelope = decode(self.send(Method::GET, "/v1/banks", None, vec![], true).await?)?;
        Ok(envelope.banks)
    }

    pub async fn resolve_bank(&self, account_number: &str, bank_code: &str) -> Result<ResolvedAccount, ApiError> {
        decode(
            self.send(
                Method::POST,
                "/v1/banks/resolve",
                Some(json!({ "account_number": account_number, "bank_code": bank_code })),
                vec![],
                true,
            )
            .await?,
        )
    }

    pub async fn withdrawal_fee(&self, amount: &str) -> Result<WithdrawalFee, ApiError> {
        decode(
            self.send(
                Method::POST,
                "/v1/withdrawals/fee",
                Some(json!({ "amount": amount })),
                vec![],
                true,
            )
            .await?,
        )
    }

    pub async fn withdraw(
        &self,
        amount: &str,
        bank_code: &str,
        account_number: &str,
        account_name: &str,
        narration: Option<&str>,
        transaction_token: &str,
    ) -> Result<WithdrawalOutcome, ApiError> {
        decode(
            self.send(
                Method::POST,
                "/v1/withdrawals",
                Some(json!({
                    "amount": amount,
                    "bank_code": bank_code,
                    "account_number": account_number,
                    "account_name": account_name,
                    "narration": narration,
                })),
                vec![
                    ("idempotency-key", Uuid::new_v4().to_string()),
                    ("x-transaction-token", transaction_token.to_string()),
                ],
                true,
            )
            .await?,
        )
    }

    pub async fn sandbox_fund(&self, account_number: &str, amount: &str) -> Result<(), ApiError> {
        self.send(
            Method::POST,
            "/v1/sandbox/fund",
            Some(json!({ "account_number": account_number, "amount": amount })),
            vec![],
            true,
        )
        .await?;
        Ok(())
    }
}

fn map_transport(error: reqwest::Error) -> ApiError {
    if error.is_timeout() {
        ApiError::Timeout
    } else if error.is_builder() {
        ApiError::Api {
            status: 0,
            code: "configuration".into(),
            message: "The app is not configured with a valid API address.".into(),
        }
    } else {
        ApiError::Network
    }
}

fn decode_error(status: u16, text: &str) -> ApiError {
    if let Ok(envelope) = serde_json::from_str::<ErrorEnvelope>(text) {
        return ApiError::from_parts(
            status,
            if envelope.error.code.is_empty() { "error".to_string() } else { envelope.error.code },
            envelope.error.message,
        );
    }
    ApiError::from_parts(status, "error", "The request could not be completed.")
}

fn decode<T: DeserializeOwned>(value: Value) -> Result<T, ApiError> {
    serde_json::from_value(value).map_err(|_| ApiError::Decode)
}

/// Serialised request body used for diagnostics in tests.
#[derive(Debug, Serialize)]
pub struct ApiProbe {
    pub base: String,
}
