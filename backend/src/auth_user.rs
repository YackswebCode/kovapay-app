use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::UserRow;
use crate::security;
use crate::state::AppState;

/// Authenticated caller. Access tokens are short lived and bound to a server
/// side session row, so signing out (or closing the account) invalidates them.
#[derive(Debug, Clone, Copy)]
pub struct Auth {
    pub user_id: Uuid,
    pub session_id: Uuid,
}

impl Auth {
    pub async fn user(&self, state: &AppState) -> Result<UserRow, AppError> {
        let user = sqlx::query_as::<_, UserRow>(&format!(
            "SELECT {} FROM users WHERE id = $1 AND status = 'active'",
            UserRow::COLUMNS
        ))
        .bind(self.user_id)
        .fetch_optional(&state.db)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Account is no longer active."))?;
        Ok(user)
    }
}

fn bearer(parts: &Parts) -> Option<String> {
    parts
        .headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl FromRequestParts<AppState> for Auth {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let token = bearer(parts).ok_or(AppError::Unauthorized("Sign in to continue."))?;
        let claims = security::read_jwt(&state.cfg.jwt_secret, &token, "access")?;

        let user_id: Uuid = claims
            .sub
            .parse()
            .map_err(|_| AppError::Unauthorized("Malformed session token."))?;
        let session_id: Uuid = claims
            .sid
            .parse()
            .map_err(|_| AppError::Unauthorized("Malformed session token."))?;

        let valid: Option<(Uuid,)> = sqlx::query_as(
            "SELECT s.id FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.id = $1 AND s.user_id = $2
               AND s.revoked_at IS NULL AND s.expires_at > now()
               AND u.status = 'active'",
        )
        .bind(session_id)
        .bind(user_id)
        .fetch_optional(&state.db)
        .await?;

        if valid.is_none() {
            return Err(AppError::Unauthorized("Session expired. Please sign in again."));
        }

        Ok(Auth { user_id, session_id })
    }
}

/// Proof that the 4-digit PIN was entered moments ago. `consume` must be called
/// by the handler once the request has passed validation, so a rejected request
/// does not silently burn the approval.
#[derive(Debug, Clone, Copy)]
pub struct Approval {
    pub user_id: Uuid,
    pub token_id: Uuid,
}

impl Approval {
    pub async fn consume(&self, state: &AppState) -> Result<(), AppError> {
        let updated = sqlx::query(
            "UPDATE txn_tokens SET used_at = now()
             WHERE id = $1 AND user_id = $2 AND used_at IS NULL AND expires_at > now()",
        )
        .bind(self.token_id)
        .bind(self.user_id)
        .execute(&state.db)
        .await?
        .rows_affected();
        if updated == 0 {
            return Err(AppError::forbidden(
                "pin_required",
                "This approval has expired. Enter your PIN to continue.",
            ));
        }
        Ok(())
    }
}

impl FromRequestParts<AppState> for Approval {
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get("x-transaction-token")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| AppError::forbidden("pin_required", "Enter your PIN to approve this action."))?;
        let claims = security::read_jwt(&state.cfg.jwt_secret, header, "txn")
            .map_err(|_| AppError::forbidden("pin_required", "Approval expired. Enter your PIN again."))?;
        let user_id = claims
            .sub
            .parse::<Uuid>()
            .map_err(|_| AppError::Unauthorized("Malformed token."))?;
        let token_id = claims
            .jti
            .parse::<Uuid>()
            .map_err(|_| AppError::Unauthorized("Malformed token."))?;
        Ok(Approval { user_id, token_id })
    }
}
