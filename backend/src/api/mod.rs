pub mod auth;
pub mod kyc;
pub mod money;
pub mod notifications;
pub mod profile;
pub mod wallets;
pub mod webhooks;

use axum::http::HeaderMap;
use serde_json::Value;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::state::AppState;

pub fn client_ip(headers: &HeaderMap) -> String {
    headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(',').next())
        .map(|v| v.trim().to_string())
        .or_else(|| headers.get("x-real-ip").and_then(|v| v.to_str().ok()).map(str::to_string))
        .unwrap_or_else(|| "unknown".into())
}

pub fn user_agent(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.chars().take(200).collect())
}

pub async fn audit(
    state: &AppState,
    user_id: Option<Uuid>,
    action: &str,
    headers: &HeaderMap,
    metadata: Value,
) {
    let result = sqlx::query(
        "INSERT INTO audit_logs (id, user_id, action, ip_address, user_agent, metadata)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(action)
    .bind(client_ip(headers))
    .bind(user_agent(headers))
    .bind(metadata)
    .execute(&state.db)
    .await;
    if let Err(e) = result {
        tracing::warn!(error = %e, action, "could not write audit log");
    }
}

pub fn normalize_email(email: &str) -> AppResult<String> {
    let email = email.trim().to_ascii_lowercase();
    let valid = email.len() >= 6
        && email.len() <= 254
        && !email.contains(char::is_whitespace)
        && email.matches('@').count() == 1
        && email
            .split_once('@')
            .map(|(local, domain)| {
                !local.is_empty()
                    && domain.contains('.')
                    && !domain.starts_with('.')
                    && !domain.ends_with('.')
            })
            .unwrap_or(false);
    if !valid {
        return Err(AppError::validation("email", "Enter a valid email address."));
    }
    Ok(email)
}

pub fn validate_password(password: &str, email: &str) -> AppResult<()> {
    let len = password.chars().count();
    if len < 8 {
        return Err(AppError::validation("password", "Use at least 8 characters."));
    }
    if len > 128 {
        return Err(AppError::validation("password", "Password is too long."));
    }
    if password.eq_ignore_ascii_case(email) {
        return Err(AppError::validation("password", "Password cannot be your email address."));
    }
    Ok(())
}

pub fn validate_pin(pin: &str) -> AppResult<()> {
    let pin = pin.trim();
    if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return Err(AppError::validation("pin", "Your PIN must be 4 digits."));
    }
    let bytes = pin.as_bytes();
    if bytes.windows(2).all(|w| w[0] == w[1]) {
        return Err(AppError::validation("pin", "Choose a less obvious PIN."));
    }
    let ascending = b"0123456789".windows(4).any(|w| w == bytes);
    let descending = b"9876543210".windows(4).any(|w| w == bytes);
    if ascending || descending {
        return Err(AppError::validation("pin", "Choose a less obvious PIN."));
    }
    Ok(())
}

pub fn validate_name(name: &str) -> AppResult<String> {
    let name = name.trim();
    if name.chars().count() < 2 {
        return Err(AppError::validation("full_name", "Enter your full name."));
    }
    if name.chars().count() > 120 {
        return Err(AppError::validation("full_name", "Name is too long."));
    }
    Ok(name.to_string())
}

/// Normalises Nigerian numbers to E.164. International input is passed through.
pub fn normalize_phone(phone: Option<String>) -> AppResult<Option<String>> {
    let Some(raw) = phone else { return Ok(None) };
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit() || *c == '+').collect();
    if digits.is_empty() {
        return Ok(None);
    }
    if let Some(rest) = digits.strip_prefix("+") {
        if rest.len() < 8 || rest.len() > 15 {
            return Err(AppError::validation("phone_number", "Enter a valid phone number."));
        }
        return Ok(Some(format!("+{rest}")));
    }
    if digits.len() == 11 && digits.starts_with('0') {
        return Ok(Some(format!("+234{}", &digits[1..])));
    }
    if digits.len() == 13 && digits.starts_with("234") {
        return Ok(Some(format!("+{digits}")));
    }
    Err(AppError::validation("phone_number", "Use a format like +2348012345678."))
}

/// Parses a client supplied decimal amount into a `BigDecimal` and enforces
/// positive, finite and precision-bounded values.
pub fn parse_amount(raw: &str, field: &str) -> AppResult<sqlx::types::BigDecimal> {
    use std::str::FromStr;
    let cleaned = raw.trim().replace(',', "");
    let value = sqlx::types::BigDecimal::from_str(&cleaned)
        .map_err(|_| AppError::validation(field, "Enter a valid amount."))?;
    if value <= sqlx::types::BigDecimal::from(0) {
        return Err(AppError::validation(field, "Amount must be greater than zero."));
    }
    let text = value.to_string();
    if let Some((_, frac)) = text.split_once('.') {
        if frac.len() > 8 {
            return Err(AppError::validation(field, "Too many decimal places."));
        }
    }
    Ok(value)
}

pub fn amount_to_f64(value: &sqlx::types::BigDecimal) -> f64 {
    use std::str::FromStr;
    f64::from_str(&value.to_string()).unwrap_or(0.0)
}

/// Reads the `Idempotency-Key` header; money endpoints require one so retries
/// never double-spend.
pub fn idempotency_key(headers: &HeaderMap) -> AppResult<String> {
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
        .filter(|v| (8..=128).contains(&v.len()) && v.chars().all(|c| c.is_ascii_graphic()))
        .ok_or_else(|| {
            AppError::validation(
                "idempotency_key",
                "Send an Idempotency-Key header of 8-128 printable characters.",
            )
        })?;
    Ok(key)
}
