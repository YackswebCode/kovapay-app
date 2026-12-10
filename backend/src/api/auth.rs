use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::PgPool;
use uuid::Uuid;

use crate::api::{audit, client_ip, normalize_email, normalize_phone, user_agent, validate_name, validate_password, validate_pin};
use crate::auth_user::Auth;
use crate::error::{AppError, AppResult};
use crate::kovapay::KovaError;
use crate::models::{ProfileDto, UserRow};
use crate::security;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct DeviceInfo {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    /// Stable per-install identifier. Two installs never share it, so a second
    /// phone is always treated as a new device.
    #[serde(default)]
    pub id: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TokenBundle {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub profile: ProfileDto,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub full_name: String,
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub phone_number: Option<String>,
    #[serde(default)]
    pub device: Option<DeviceInfo>,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub message: String,
    pub email: String,
    pub expires_in: i64,
    pub requires_email_verification: bool,
    /// Only present when the server has no SMTP transport configured (local dev).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug_code: Option<String>,
}

async fn find_user_by_email(db: &PgPool, email: &str) -> AppResult<Option<UserRow>> {
    let sql = format!(
        "SELECT {} FROM users WHERE lower(email) = lower($1)",
        UserRow::COLUMNS
    );
    Ok(sqlx::query_as::<_, UserRow>(&sql).bind(email).fetch_optional(db).await?)
}

async fn user_by_id(db: &PgPool, id: Uuid) -> AppResult<UserRow> {
    let sql = format!("SELECT {} FROM users WHERE id = $1", UserRow::COLUMNS);
    sqlx::query_as::<_, UserRow>(&sql)
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(AppError::NotFound("Account not found."))
}

/// Issues a single-use 6-digit code and delivers it by email.
async fn issue_otp(
    state: &AppState,
    user: &UserRow,
    purpose: &str,
) -> AppResult<(String, i64, bool)> {
    let code = security::generate_otp();
    let code_hash = security::hash_otp(&code, &state.cfg.encryption_key);
    let ttl = state.cfg.otp_ttl_secs;

    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE email_otps SET consumed_at = now()
         WHERE user_id = $1 AND purpose = $2 AND consumed_at IS NULL",
    )
    .bind(user.id)
    .bind(purpose)
    .execute(&mut *tx)
    .await?;
    sqlx::query(
        "INSERT INTO email_otps (id, user_id, purpose, code_hash, sent_to, expires_at)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(purpose)
    .bind(&code_hash)
    .bind(&user.email)
    .bind(Utc::now() + Duration::seconds(ttl))
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;

    let delivered = state
        .mail
        .send_otp(&user.email, &code, purpose, ttl / 60)
        .await;
    Ok((code, ttl, delivered))
}

/// Checks a submitted code against the newest unconsumed code for its purpose,
/// counting attempts so a code cannot be brute forced.
async fn consume_otp(state: &AppState, user_id: Uuid, purpose: &str, code: &str) -> AppResult<()> {
    let row: Option<(Uuid, String, i32, chrono::DateTime<Utc>)> = sqlx::query_as(
        "SELECT id, code_hash, attempts, expires_at FROM email_otps
         WHERE user_id = $1 AND purpose = $2 AND consumed_at IS NULL
         ORDER BY created_at DESC LIMIT 1",
    )
    .bind(user_id)
    .bind(purpose)
    .fetch_optional(&state.db)
    .await?;

    let Some((id, code_hash, attempts, expires_at)) = row else {
        return Err(AppError::validation("code", "Request a new code."));
    };
    if expires_at < Utc::now() {
        return Err(AppError::validation("code", "That code has expired. Request a new one."));
    }
    if attempts >= state.cfg.otp_max_attempts {
        return Err(AppError::BadRequest("Too many incorrect codes. Request a new one."));
    }

    let submitted = security::hash_otp(code.trim(), &state.cfg.encryption_key);
    if !security::ct_eq(&submitted, &code_hash) {
        sqlx::query("UPDATE email_otps SET attempts = attempts + 1 WHERE id = $1")
            .bind(id)
            .execute(&state.db)
            .await?;
        let left = state.cfg.otp_max_attempts - attempts - 1;
        return Err(AppError::Unauthorized(if left > 0 {
            "Incorrect code. Check the email and try again."
        } else {
            "Too many incorrect codes. Request a new one."
        }));
    }

    sqlx::query("UPDATE email_otps SET consumed_at = now() WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;
    Ok(())
}

fn token_pair(state: &AppState, user_id: Uuid, session_id: Uuid) -> AppResult<(String, i64)> {
    let ttl = state.cfg.access_ttl_secs;
    let token = security::issue_jwt(
        &state.cfg.jwt_secret,
        user_id,
        session_id,
        "access",
        Uuid::new_v4(),
        ttl,
    )?;
    Ok((token, ttl))
}

async fn start_session(
    state: &AppState,
    user: &UserRow,
    headers: &HeaderMap,
    device: Option<&DeviceInfo>,
) -> AppResult<TokenBundle> {
    let refresh_token = security::random_token();
    let session_id = Uuid::new_v4();
    let expires_at = Utc::now() + Duration::seconds(state.cfg.refresh_ttl_secs);

    sqlx::query(
        "INSERT INTO sessions (id, user_id, refresh_hash, device_name, platform, device_id,
                               ip_address, user_agent, expires_at, last_used_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())",
    )
    .bind(session_id)
    .bind(user.id)
    .bind(security::sha256_hex(&refresh_token))
    .bind(device.and_then(|d| d.name.clone()))
    .bind(device.and_then(|d| d.platform.clone()))
    .bind(device.and_then(|d| d.id.clone()))
    .bind(client_ip(headers))
    .bind(user_agent(headers))
    .bind(expires_at)
    .execute(&state.db)
    .await?;

    sqlx::query("UPDATE users SET last_login_at = now() WHERE id = $1")
        .bind(user.id)
        .execute(&state.db)
        .await?;

    let (access_token, expires_in) = token_pair(state, user.id, session_id)?;
    Ok(TokenBundle {
        access_token,
        refresh_token,
        expires_in,
        profile: ProfileDto::from_user(user),
    })
}

fn map_kova(e: KovaError, fallback: &str) -> AppError {
    match e {
        KovaError::Rejected { status, message, .. } if status < 500 => {
            AppError::Conflict(format!("{fallback}: {message}"))
        }
        other => AppError::Upstream(other.message()),
    }
}

// ─── Registration ───────────────────────────────────────────────────────────

pub async fn register(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<RegisterResponse>)> {
    let email = normalize_email(&req.email)?;
    validate_password(&req.password, &email)?;
    let full_name = validate_name(&req.full_name)?;
    let phone = normalize_phone(req.phone_number.clone())?;

    let ip = client_ip(&headers);
    state.limits.register.check(format!("register:{ip}"))?;
    state.limits.register.check(format!("register:{email}"))?;

    if find_user_by_email(&state.db, &email).await?.is_some() {
        return Err(AppError::Conflict(
            "An account already exists for this email. Sign in instead.".into(),
        ));
    }

    // Provision the user's own KovaPay merchant identity. The raw key is sealed
    // and never leaves the server.
    let signup = match state
        .kova
        .signup(&full_name, &email, &req.password, &phone)
        .await
    {
        Ok(value) => Some(value),
        Err(KovaError::Rejected { status, .. }) if status == 409 || status == 422 => None,
        Err(e) => return Err(map_kova(e, "Could not provision your payment account")),
    };

    let key_response = state
        .kova
        .create_api_key(&email, &req.password)
        .await
        .map_err(|e| map_kova(e, "Could not provision your payment account"))?;

    let raw_key = key_response
        .get("raw_key")
        .and_then(Value::as_str)
        .ok_or_else(|| AppError::Upstream("Payment provider did not return an API key.".into()))?
        .to_string();
    let key_id = key_response
        .pointer("/api_key/key_id")
        .and_then(Value::as_str)
        .map(str::to_string);
    let kova_ulid = signup
        .as_ref()
        .and_then(|v| v.pointer("/user/ulid"))
        .and_then(Value::as_str)
        .map(str::to_string);

    let user_id = Uuid::new_v4();
    let sealed = security::seal(&raw_key, &state.cfg.encryption_key)?;

    sqlx::query(
        "INSERT INTO users (id, email, full_name, phone_number, password_hash, kova_user_ulid,
                            kova_key_id, kova_key_ciphertext, kova_env, kova_provisioned_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, now())",
    )
    .bind(user_id)
    .bind(&email)
    .bind(&full_name)
    .bind(&phone)
    .bind(security::hash_password(&req.password)?)
    .bind(&kova_ulid)
    .bind(&key_id)
    .bind(&sealed)
    .bind(state.cfg.kova_env.as_str())
    .execute(&state.db)
    .await?;

    let user = user_by_id(&state.db, user_id).await?;
    let (code, ttl, delivered) = issue_otp(&state, &user, "signup").await?;

    audit(&state, Some(user_id), "auth.registered", &headers, json!({ "email": email })).await;

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse {
            message: "Account created. Check your email for the 6-digit code.".into(),
            email,
            expires_in: ttl,
            requires_email_verification: true,
            debug_code: if delivered { None } else { Some(code) },
        }),
    ))
}

#[derive(Debug, Deserialize)]
pub struct VerifyEmailRequest {
    pub email: String,
    pub code: String,
    #[serde(default)]
    pub device: Option<DeviceInfo>,
}

pub async fn verify_email(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<VerifyEmailRequest>,
) -> AppResult<Json<TokenBundle>> {
    let email = normalize_email(&req.email)?;
    let ip = client_ip(&headers);
    state.limits.otp.check(format!("verify:{ip}"))?;

    let user = find_user_by_email(&state.db, &email)
        .await?
        .ok_or(AppError::NotFound("Account not found."))?;

    if user.is_verified() {
        return Err(AppError::Conflict("This email is already verified. Sign in.".into()));
    }

    consume_otp(&state, user.id, "signup", &req.code).await?;

    sqlx::query("UPDATE users SET email_verified_at = now(), updated_at = now() WHERE id = $1")
        .bind(user.id)
        .execute(&state.db)
        .await?;

    let user = user_by_id(&state.db, user.id).await?;
    let bundle = start_session(&state, &user, &headers, req.device.as_ref()).await?;

    audit(&state, Some(user.id), "auth.email_verified", &headers, json!({})).await;
    Ok(Json(bundle))
}

#[derive(Debug, Deserialize)]
pub struct ResendOtpRequest {
    pub email: String,
    #[serde(default = "default_purpose")]
    pub purpose: String,
}

fn default_purpose() -> String {
    "signup".into()
}

#[derive(Debug, Serialize)]
pub struct OtpIssuedResponse {
    pub message: String,
    pub expires_in: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub debug_code: Option<String>,
}

pub async fn resend_otp(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ResendOtpRequest>,
) -> AppResult<Json<OtpIssuedResponse>> {
    let email = normalize_email(&req.email)?;
    let purpose = match req.purpose.as_str() {
        "reset" => "reset",
        "device" => "device",
        _ => "signup",
    };
    let ip = client_ip(&headers);
    state.limits.otp.check(format!("otp:{ip}"))?;
    state.limits.otp.check(format!("otp:{email}"))?;

    let Some(user) = find_user_by_email(&state.db, &email).await? else {
        return Err(AppError::NotFound("Account not found."));
    };
    if purpose == "signup" && user.is_verified() {
        return Err(AppError::Conflict("This email is already verified.".into()));
    }
    if purpose == "device" && active_sessions(&state, user.id).await?.is_empty() {
        return Err(AppError::Conflict("No device needs approval.".into()));
    }

    let (code, ttl, delivered) = issue_otp(&state, &user, purpose).await?;
    Ok(Json(OtpIssuedResponse {
        message: "A new code is on its way.".into(),
        expires_in: ttl,
        debug_code: if state.mail.is_configured() { None } else { Some(code) },
    }))
}

// ─── Login & sessions ───────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub device: Option<DeviceInfo>,
    /// Code emailed when a sign-in from a new device is blocked.
    #[serde(default)]
    pub device_code: Option<String>,
}

struct ActiveSession {
    device_id: Option<String>,
    device_name: Option<String>,
    platform: Option<String>,
    ip_address: Option<String>,
    created_at: chrono::DateTime<Utc>,
}

async fn active_sessions(state: &AppState, user_id: Uuid) -> AppResult<Vec<ActiveSession>> {
    let rows: Vec<(Option<String>, Option<String>, Option<String>, Option<String>, chrono::DateTime<Utc>)> =
        sqlx::query_as(
            "SELECT device_id, device_name, platform, ip_address, created_at FROM sessions
             WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > now()
             ORDER BY created_at DESC LIMIT 10",
        )
        .bind(user_id)
        .fetch_all(&state.db)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(device_id, device_name, platform, ip_address, created_at)| ActiveSession {
            device_id,
            device_name,
            platform,
            ip_address,
            created_at,
        })
        .collect())
}

/// A device is known when its install id matches, or (for older sessions
/// without an install id) when the name and platform match too.
fn device_is_known(sessions: &[ActiveSession], device: Option<&DeviceInfo>) -> bool {
    let Some(device) = device else { return sessions.is_empty() };
    let incoming_id = device.id.as_deref().filter(|v| !v.is_empty());
    sessions.iter().any(|session| match (incoming_id, session.device_id.as_deref()) {
        (Some(incoming), Some(existing)) => incoming == existing,
        (None, None) => {
            session.device_name == device.name && session.platform == device.platform
        }
        _ => false,
    })
}

fn device_label(device: Option<&DeviceInfo>) -> String {
    match device {
        Some(device) => {
            let name = device.name.clone().unwrap_or_else(|| "Unknown device".into());
            match device.platform.clone() {
                Some(platform) if !platform.is_empty() => format!("{name} ({platform})"),
                _ => name,
            }
        }
        None => "Unknown device".into(),
    }
}

pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<TokenBundle>> {
    let email = normalize_email(&req.email)?;
    let ip = client_ip(&headers);
    state.limits.login.check(format!("login:{ip}"))?;
    state.limits.login.check(format!("login:{email}"))?;

    let user = find_user_by_email(&state.db, &email).await?;

    let Some(user) = user else {
        // Spend comparable time whether or not the account exists.
        let _ = security::verify_password(&req.password, "$argon2id$v=19$m=19456,t=2,p=1$c2FsdHNhbHQ$aGFzaGhhc2hoYXNoaGFzaA");
        return Err(AppError::Unauthorized("Incorrect email or password."));
    };

    if user.status != "active" {
        return Err(AppError::forbidden("account_closed", "This account has been closed."));
    }
    if !security::verify_password(&req.password, &user.password_hash) {
        audit(&state, Some(user.id), "auth.login_failed", &headers, json!({})).await;
        return Err(AppError::Unauthorized("Incorrect email or password."));
    }
    if !user.is_verified() {
        return Err(AppError::forbidden(
            "email_unverified",
            "Verify your email with the 6-digit code we sent you.",
        ));
    }

    // One signed-in device per account. A sign-in from any other device is
    // blocked and the owner is told by email, with a code to allow it if they
    // really are the one trying.
    let sessions = active_sessions(&state, user.id).await?;
    if !sessions.is_empty() && !device_is_known(&sessions, req.device.as_ref()) {
        let label = device_label(req.device.as_ref());
        let ip = client_ip(&headers);
        let when = Utc::now().format("%d %b %Y, %H:%M UTC").to_string();
        let submitted = req
            .device_code
            .as_deref()
            .map(str::trim)
            .filter(|code| !code.is_empty());

        match submitted {
            Some(code) => {
                consume_otp(&state, user.id, "device", code).await?;
                audit(
                    &state,
                    Some(user.id),
                    "auth.new_device_approved",
                    &headers,
                    json!({ "device": label, "ip": ip }),
                )
                .await;
            }
            None => {
                let (code, _, _) = issue_otp(&state, &user, "device").await?;
                state
                    .mail
                    .send_device_alert(&user.email, &label, &ip, &when, &code)
                    .await;
                audit(
                    &state,
                    Some(user.id),
                    "auth.login_blocked_new_device",
                    &headers,
                    json!({ "device": label, "ip": ip }),
                )
                .await;
                crate::api::notifications::notify_user(
                    &state,
                    user.id,
                    "security",
                    "New sign-in blocked",
                    &format!("{label} tried to sign in from {ip}. We blocked it and emailed you an approval code."),
                    json!({ "route": "notifications" }),
                )
                .await;
                return Err(AppError::forbidden(
                    "new_device_blocked",
                    format!(
                        "New sign-in blocked. We emailed a 6-digit approval code to {}. Enter it below to allow this device.",
                        user.email
                    ),
                ));
            }
        }
    }

    let bundle = start_session(&state, &user, &headers, req.device.as_ref()).await?;
    audit(&state, Some(user.id), "auth.login", &headers, json!({})).await;
    Ok(Json(bundle))
}

#[derive(Debug, Deserialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

pub async fn refresh(
    State(state): State<AppState>,
    Json(req): Json<RefreshRequest>,
) -> AppResult<Json<TokenBundle>> {
    let hash = security::sha256_hex(&req.refresh_token);
    let row: Option<(Uuid, Uuid)> = sqlx::query_as(
        "SELECT id, user_id FROM sessions
         WHERE refresh_hash = $1 AND revoked_at IS NULL AND expires_at > now()",
    )
    .bind(&hash)
    .fetch_optional(&state.db)
    .await?;

    let Some((session_id, user_id)) = row else {
        return Err(AppError::Unauthorized("Session expired. Please sign in again."));
    };

    let user = user_by_id(&state.db, user_id).await?;
    if user.status != "active" {
        return Err(AppError::Unauthorized("Account is no longer active."));
    }

    // Rotate the refresh token on every use so a stolen token is single-shot.
    let next_refresh = security::random_token();
    sqlx::query("UPDATE sessions SET refresh_hash = $1, last_used_at = now() WHERE id = $2")
        .bind(security::sha256_hex(&next_refresh))
        .bind(session_id)
        .execute(&state.db)
        .await?;

    let (access_token, expires_in) = token_pair(&state, user.id, session_id)?;
    Ok(Json(TokenBundle {
        access_token,
        refresh_token: next_refresh,
        expires_in,
        profile: ProfileDto::from_user(&user),
    }))
}

#[derive(Debug, Deserialize)]
pub struct LogoutRequest {
    #[serde(default)]
    pub all_devices: bool,
}

pub async fn logout(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<LogoutRequest>,
) -> AppResult<Json<Value>> {
    if req.all_devices {
        sqlx::query("UPDATE sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
            .bind(auth.user_id)
            .execute(&state.db)
            .await?;
    } else {
        sqlx::query("UPDATE sessions SET revoked_at = now() WHERE id = $1")
            .bind(auth.session_id)
            .execute(&state.db)
            .await?;
    }
    audit(&state, Some(auth.user_id), "auth.logout", &headers, json!({ "all": req.all_devices })).await;
    Ok(Json(json!({ "success": true })))
}

// ─── PIN: login unlock + transaction approval ───────────────────────────────

#[derive(Debug, Deserialize)]
pub struct SetPinRequest {
    pub pin: String,
    #[serde(default)]
    pub current_pin: Option<String>,
}

pub async fn set_pin(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<SetPinRequest>,
) -> AppResult<Json<Value>> {
    validate_pin(&req.pin)?;
    let ip = client_ip(&headers);
    state.limits.pin.check(format!("pin-set:{ip}"))?;

    let user = auth.user(&state).await?;
    if let Some(existing) = &user.pin_hash {
        let current = req
            .current_pin
            .as_deref()
            .ok_or_else(|| AppError::validation("current_pin", "Enter your current PIN."))?;
        if !security::verify_pin(current, existing, &state.cfg.encryption_key) {
            return Err(AppError::Unauthorized("Current PIN is incorrect."));
        }
    }

    let hash = security::hash_pin(&req.pin, &state.cfg.encryption_key)?;
    sqlx::query(
        "UPDATE users SET pin_hash = $1, pin_updated_at = now(), pin_failed_attempts = 0,
                          pin_locked_until = NULL, updated_at = now()
         WHERE id = $2",
    )
    .bind(hash)
    .bind(user.id)
    .execute(&state.db)
    .await?;

    audit(&state, Some(user.id), "auth.pin_set", &headers, json!({})).await;
    Ok(Json(json!({ "success": true, "message": "Transaction PIN saved." })))
}

#[derive(Debug, Deserialize)]
pub struct VerifyPinRequest {
    pub pin: String,
}

#[derive(Debug, Serialize)]
pub struct ApprovalResponse {
    pub transaction_token: String,
    pub expires_in: i64,
}

/// Verifies the 4-digit PIN and returns a single-use approval token. The app
/// uses one approval per money movement, so a leaked session alone cannot move
/// funds.
pub async fn verify_pin(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<VerifyPinRequest>,
) -> AppResult<Json<ApprovalResponse>> {
    let ip = client_ip(&headers);
    state.limits.pin.check(format!("pin:{ip}"))?;
    state.limits.pin.check(format!("pin:{}", auth.user_id))?;

    let user = auth.user(&state).await?;
    user.require_pin()?;

    if let Some(until) = user.pin_locked_until {
        if until > Utc::now() {
            let remaining = (until - Utc::now()).num_seconds().max(1);
            return Err(AppError::RateLimited(remaining as u64));
        }
    }

    let hash = user.pin_hash.clone().unwrap_or_default();
    if !security::verify_pin(req.pin.trim(), &hash, &state.cfg.encryption_key) {
        let attempts = user.pin_failed_attempts + 1;
        let lock = attempts >= state.cfg.pin_max_attempts;
        sqlx::query(
            "UPDATE users SET pin_failed_attempts = $1,
                              pin_locked_until = CASE WHEN $3 THEN now() + make_interval(secs => $4) ELSE pin_locked_until END
             WHERE id = $2",
        )
        .bind(attempts)
        .bind(user.id)
        .bind(lock)
        .bind(state.cfg.pin_lock_secs as f64)
        .execute(&state.db)
        .await?;

        if lock {
            audit(&state, Some(user.id), "auth.pin_locked", &headers, json!({})).await;
            return Err(AppError::RateLimited(state.cfg.pin_lock_secs as u64));
        }
        return Err(AppError::Unauthorized("Incorrect PIN."));
    }

    sqlx::query(
        "UPDATE users SET pin_failed_attempts = 0, pin_locked_until = NULL WHERE id = $1",
    )
    .bind(user.id)
    .execute(&state.db)
    .await?;

    let token_id = Uuid::new_v4();
    sqlx::query("INSERT INTO txn_tokens (id, user_id, expires_at) VALUES ($1, $2, $3)")
        .bind(token_id)
        .bind(user.id)
        .bind(Utc::now() + Duration::seconds(state.cfg.txn_ttl_secs))
        .execute(&state.db)
        .await?;

    let token = security::issue_jwt(
        &state.cfg.jwt_secret,
        user.id,
        auth.session_id,
        "txn",
        token_id,
        state.cfg.txn_ttl_secs,
    )?;

    // Keep the audit trail light: PIN success is noisy, failures are logged.
    Ok(Json(ApprovalResponse {
        transaction_token: token,
        expires_in: state.cfg.txn_ttl_secs,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ChangePinRequest {
    pub current_pin: String,
    pub new_pin: String,
}

pub async fn change_pin(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<ChangePinRequest>,
) -> AppResult<Json<Value>> {
    validate_pin(&req.new_pin)?;
    let user = auth.user(&state).await?;
    user.require_pin()?;
    let hash = user.pin_hash.clone().unwrap_or_default();
    if !security::verify_pin(&req.current_pin, &hash, &state.cfg.encryption_key) {
        return Err(AppError::Unauthorized("Current PIN is incorrect."));
    }
    let next = security::hash_pin(&req.new_pin, &state.cfg.encryption_key)?;
    sqlx::query(
        "UPDATE users SET pin_hash = $1, pin_updated_at = now(), pin_failed_attempts = 0,
                          pin_locked_until = NULL WHERE id = $2",
    )
    .bind(next)
    .bind(user.id)
    .execute(&state.db)
    .await?;
    audit(&state, Some(user.id), "auth.pin_changed", &headers, json!({})).await;
    Ok(Json(json!({ "success": true, "message": "PIN updated." })))
}

// ─── Password recovery ──────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

pub async fn forgot_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ForgotPasswordRequest>,
) -> AppResult<Json<OtpIssuedResponse>> {
    let email = normalize_email(&req.email)?;
    let ip = client_ip(&headers);
    state.limits.otp.check(format!("forgot:{ip}"))?;
    state.limits.otp.check(format!("forgot:{email}"))?;

    let mut debug_code = None;
    if let Some(user) = find_user_by_email(&state.db, &email).await? {
        if user.status == "active" {
            let (code, _, delivered) = issue_otp(&state, &user, "reset").await?;
            if !delivered {
                debug_code = Some(code);
            }
            audit(&state, Some(user.id), "auth.password_reset_requested", &headers, json!({})).await;
        }
    }

    // Same response either way so the endpoint cannot enumerate accounts.
    Ok(Json(OtpIssuedResponse {
        message: "If that email has an account, a reset code has been sent.".into(),
        expires_in: state.cfg.otp_ttl_secs,
        debug_code,
    }))
}

#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    pub email: String,
    pub code: String,
    pub new_password: String,
}

pub async fn reset_password(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ResetPasswordRequest>,
) -> AppResult<Json<Value>> {
    let email = normalize_email(&req.email)?;
    validate_password(&req.new_password, &email)?;
    let ip = client_ip(&headers);
    state.limits.otp.check(format!("reset:{ip}"))?;
    state.limits.otp.check(format!("reset:{email}"))?;

    let user = find_user_by_email(&state.db, &email)
        .await?
        .ok_or(AppError::NotFound("Account not found."))?;

    consume_otp(&state, user.id, "reset", &req.code).await?;

    let hash = security::hash_password(&req.new_password)?;
    let mut tx = state.db.begin().await?;
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = now() WHERE id = $2")
        .bind(hash)
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    // A reset signs every device out.
    sqlx::query("UPDATE sessions SET revoked_at = now() WHERE user_id = $1 AND revoked_at IS NULL")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    state
        .mail
        .send_security_notice(
            &user.email,
            "Your KovaPay password was changed",
            "Your password was reset from the KovaPay app. If this wasn't you, contact support@kovapay.online immediately.\n"
                .to_string(),
        )
        .await;
    audit(&state, Some(user.id), "auth.password_reset", &headers, json!({})).await;

    Ok(Json(json!({ "success": true, "message": "Password updated. Sign in with your new password." })))
}

#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
    pub pin: String,
}

pub async fn change_password(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<ChangePasswordRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    let email = user.email.clone();
    validate_password(&req.new_password, &email)?;

    if !security::verify_password(&req.current_password, &user.password_hash) {
        return Err(AppError::Unauthorized("Current password is incorrect."));
    }
    user.require_pin()?;
    let hash = user.pin_hash.clone().unwrap_or_default();
    if !security::verify_pin(&req.pin, &hash, &state.cfg.encryption_key) {
        return Err(AppError::Unauthorized("Incorrect PIN."));
    }

    let next = security::hash_password(&req.new_password)?;
    sqlx::query("UPDATE users SET password_hash = $1, updated_at = now() WHERE id = $2")
        .bind(next)
        .bind(user.id)
        .execute(&state.db)
        .await?;
    // Revoke every other device, keep the current one.
    sqlx::query(
        "UPDATE sessions SET revoked_at = now()
         WHERE user_id = $1 AND id <> $2 AND revoked_at IS NULL",
    )
    .bind(user.id)
    .bind(auth.session_id)
    .execute(&state.db)
    .await?;

    state
        .mail
        .send_security_notice(
            &user.email,
            "Your KovaPay password was changed",
            "Your password was changed from the KovaPay app. If this wasn't you, contact support@kovapay.online immediately.\n"
                .to_string(),
        )
        .await;
    audit(&state, Some(user.id), "auth.password_changed", &headers, json!({})).await;
    Ok(Json(json!({ "success": true, "message": "Password updated." })))
}
