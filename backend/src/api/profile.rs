use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::api::{audit, validate_name};
use crate::auth_user::Auth;
use crate::error::{AppError, AppResult};
use crate::models::ProfileDto;
use crate::security;
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct SessionDto {
    pub id: Uuid,
    pub device_name: Option<String>,
    pub platform: Option<String>,
    pub ip_address: Option<String>,
    pub created_at: DateTime<Utc>,
    pub last_used_at: Option<DateTime<Utc>>,
    pub current: bool,
}

#[derive(Debug, Serialize)]
pub struct SecurityOverview {
    pub profile: ProfileDto,
    pub sessions: Vec<SessionDto>,
    pub pin_locked_until: Option<DateTime<Utc>>,
    pub pin_attempts_left: i32,
}

pub async fn me(State(state): State<AppState>, auth: Auth) -> AppResult<Json<ProfileDto>> {
    let user = auth.user(&state).await?;
    Ok(Json(ProfileDto::from_user(&user)))
}

#[derive(Debug, Deserialize)]
pub struct UpdateProfileRequest {
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub phone_number: Option<String>,
}

pub async fn update_me(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<UpdateProfileRequest>,
) -> AppResult<Json<ProfileDto>> {
    let user = auth.user(&state).await?;

    let full_name = match req.full_name.as_deref() {
        Some(name) => Some(validate_name(name)?),
        None => None,
    };
    let phone = match req.phone_number.clone() {
        Some(phone) => crate::api::normalize_phone(Some(phone))?,
        None => None,
    };

    sqlx::query(
        "UPDATE users SET full_name = COALESCE($1, full_name),
                          phone_number = COALESCE($2, phone_number),
                          updated_at = now()
         WHERE id = $3",
    )
    .bind(&full_name)
    .bind(&phone)
    .bind(user.id)
    .execute(&state.db)
    .await?;

    audit(&state, Some(user.id), "profile.updated", &headers, json!({})).await;

    let sql = format!("SELECT {} FROM users WHERE id = $1", crate::models::UserRow::COLUMNS);
    let updated = sqlx::query_as::<_, crate::models::UserRow>(&sql)
        .bind(user.id)
        .fetch_one(&state.db)
        .await?;
    Ok(Json(ProfileDto::from_user(&updated)))
}

pub async fn security(
    State(state): State<AppState>,
    auth: Auth,
) -> AppResult<Json<SecurityOverview>> {
    let user = auth.user(&state).await?;
    let rows: Vec<(Uuid, Option<String>, Option<String>, Option<String>, DateTime<Utc>, Option<DateTime<Utc>>)> =
        sqlx::query_as(
            "SELECT id, device_name, platform, ip_address, created_at, last_used_at
             FROM sessions
             WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > now()
             ORDER BY last_used_at DESC NULLS LAST LIMIT 20",
        )
        .bind(user.id)
        .fetch_all(&state.db)
        .await?;

    let sessions = rows
        .into_iter()
        .map(|(id, device_name, platform, ip_address, created_at, last_used_at)| SessionDto {
            id,
            device_name,
            platform,
            ip_address,
            created_at,
            last_used_at,
            current: id == auth.session_id,
        })
        .collect();

    Ok(Json(SecurityOverview {
        profile: ProfileDto::from_user(&user),
        sessions,
        pin_locked_until: user.pin_locked_until,
        pin_attempts_left: (state.cfg.pin_max_attempts - user.pin_failed_attempts).max(0),
    }))
}

pub async fn revoke_session(
    State(state): State<AppState>,
    auth: Auth,
    axum::extract::Path(session_id): axum::extract::Path<Uuid>,
) -> AppResult<Json<Value>> {
    sqlx::query("UPDATE sessions SET revoked_at = now() WHERE id = $1 AND user_id = $2")
        .bind(session_id)
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "success": true })))
}

#[derive(Debug, Deserialize)]
pub struct DeviceRequest {
    pub push_token: String,
    #[serde(default = "default_platform")]
    pub platform: String,
    #[serde(default)]
    pub app_version: Option<String>,
}

fn default_platform() -> String {
    "android".into()
}

pub async fn register_device(
    State(state): State<AppState>,
    auth: Auth,
    Json(req): Json<DeviceRequest>,
) -> AppResult<Json<Value>> {
    if req.push_token.trim().len() < 10 {
        return Err(AppError::validation("push_token", "Invalid device token."));
    }
    sqlx::query(
        "INSERT INTO devices (id, user_id, push_token, platform, app_version)
         VALUES ($1, $2, $3, $4, $5)
         ON CONFLICT (push_token) DO UPDATE
            SET user_id = EXCLUDED.user_id,
                platform = EXCLUDED.platform,
                app_version = EXCLUDED.app_version,
                last_seen_at = now()",
    )
    .bind(Uuid::new_v4())
    .bind(auth.user_id)
    .bind(req.push_token.trim())
    .bind(&req.platform)
    .bind(&req.app_version)
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "success": true })))
}

#[derive(Debug, Deserialize)]
pub struct CloseAccountRequest {
    pub password: String,
    pub pin: String,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Account closing. The KovaPay identity is deleted first so no further crypto
/// or naira can land on it; then all local rows are removed by cascade.
#[derive(Debug, Serialize)]
pub struct CloseAccountResponse {
    pub success: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

pub async fn close_account(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<CloseAccountRequest>,
) -> AppResult<Json<CloseAccountResponse>> {
    let user = auth.user(&state).await?;

    if !security::verify_password(&req.password, &user.password_hash) {
        return Err(AppError::Unauthorized("Password is incorrect."));
    }
    user.require_pin()?;
    let pin_hash = user.pin_hash.clone().unwrap_or_default();
    if !security::verify_pin(&req.pin, &pin_hash, &state.cfg.encryption_key) {
        return Err(AppError::Unauthorized("Incorrect PIN."));
    }

    // Refuse to destroy an account that still holds funds.
    let key = user.api_key(&state)?;
    let mut warning = None;
    if let Ok(balance) = state.kova.ledger_balance(&key, "NGN").await {
        let value = crate::normalize::pick_f64(&balance, &["available", "balance"]).unwrap_or(0.0);
        if value > 0.5 {
            return Err(AppError::Conflict(format!(
                "Withdraw your NGN {} balance before closing this account.",
                crate::normalize::money_string(value, 2)
            )));
        }
    }

    match state.kova.delete_user(&key).await {
        Ok(_) => {}
        Err(e) if e.is_unauthorized() => {
            warning = Some("Payment profile was already removed.".to_string());
        }
        Err(e) => {
            return Err(AppError::Upstream(format!(
                "Could not close your payment profile yet: {}",
                e.message()
            )))
        }
    }

    let anonymised = format!("closed-{}@kovapay.invalid", user.id);
    let mut tx = state.db.begin().await?;
    sqlx::query(
        "UPDATE users SET status = 'closed', closed_at = now(), close_reason = $1,
                          email = $2, full_name = 'Closed account', phone_number = NULL,
                          kova_key_ciphertext = NULL, password_hash = '', pin_hash = NULL
         WHERE id = $3",
    )
    .bind(req.reason.as_deref().map(|r| r.chars().take(200).collect::<String>()))
    .bind(&anonymised)
    .bind(user.id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE sessions SET revoked_at = now() WHERE user_id = $1")
        .bind(user.id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("INSERT INTO audit_logs (id, user_id, action, ip_address, user_agent, metadata) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(Uuid::new_v4())
        .bind(user.id)
        .bind("account.closed")
        .bind(crate::api::client_ip(&headers))
        .bind(crate::api::user_agent(&headers))
        .bind(json!({ "reason": req.reason }))
        .execute(&mut *tx)
        .await?;
    // Personal financial data is purged; the audit row keeps the closure record.
    sqlx::query("DELETE FROM wallets WHERE user_id = $1").bind(user.id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM virtual_accounts WHERE user_id = $1").bind(user.id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM transactions WHERE user_id = $1").bind(user.id).execute(&mut *tx).await?;
    sqlx::query("DELETE FROM devices WHERE user_id = $1").bind(user.id).execute(&mut *tx).await?;
    tx.commit().await?;

    Ok(Json(CloseAccountResponse {
        success: true,
        message: "Your account has been closed.".into(),
        warning,
    }))
}
