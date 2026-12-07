use axum::extract::State;
use axum::http::HeaderMap;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::json;
use uuid::Uuid;

use crate::api::audit;
use crate::auth_user::Auth;
use crate::error::{AppError, AppResult};
use crate::kovapay::KovaError;
use crate::normalize::{pick_str, unwrap_envelope};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct KycStatus {
    pub status: String,
    pub full_name: Option<String>,
    pub id_type: Option<String>,
    pub id_masked: Option<String>,
    pub reference: Option<String>,
    pub verified_at: Option<DateTime<Utc>>,
    pub can_create_ngn_account: bool,
    pub can_create_usd_account: bool,
    pub can_send_crypto: bool,
    pub can_withdraw: bool,
}

pub async fn status(State(state): State<AppState>, auth: Auth) -> AppResult<Json<KycStatus>> {
    let user = auth.user(&state).await?;
    let verified = user.is_kyc_verified();
    Ok(Json(KycStatus {
        status: user.kyc_status.clone(),
        full_name: user.kyc_full_name.clone(),
        id_type: user.kyc_id_type.clone(),
        id_masked: user.kyc_id_masked.clone(),
        reference: user.kyc_reference.clone(),
        verified_at: user.kyc_verified_at,
        can_create_ngn_account: verified,
        // USD accounts additionally need a BVN or NIN on the KovaPay side.
        can_create_usd_account: verified,
        can_send_crypto: verified,
        can_withdraw: verified,
    }))
}

#[derive(Debug, Deserialize)]
pub struct VerifyIdentityRequest {
    pub id_type: String,
    pub id_number: String,
    #[serde(default)]
    pub first_name: Option<String>,
    #[serde(default)]
    pub last_name: Option<String>,
    #[serde(default)]
    pub date_of_birth: Option<String>,
    pub verification_consent: bool,
}

pub async fn verify(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<VerifyIdentityRequest>,
) -> AppResult<Json<KycStatus>> {
    let user = auth.user(&state).await?;
    let id_type = req.id_type.trim().to_ascii_lowercase();
    if !matches!(id_type.as_str(), "bvn" | "nin" | "vnin") {
        return Err(AppError::validation("id_type", "Choose BVN, NIN or vNIN."));
    }
    let number: String = req
        .id_number
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let valid = match id_type.as_str() {
        "bvn" | "nin" => number.len() == 11 && number.chars().all(|c| c.is_ascii_digit()),
        _ => number.len() == 16,
    };
    if !valid {
        return Err(AppError::validation(
            "id_number",
            if id_type == "vnin" { "vNIN must be 16 characters." } else { "Enter the 11-digit number." },
        ));
    }
    if !req.verification_consent {
        return Err(AppError::validation(
            "verification_consent",
            "Consent is required to verify your identity.",
        ));
    }
    if user.is_kyc_verified() {
        return Err(AppError::Conflict("Your identity is already verified.".into()));
    }

    let key = user.api_key(&state)?;
    let payload = json!({
        "id_type": id_type,
        "id_number": number,
        "verification_consent": true,
        "first_name": req.first_name,
        "last_name": req.last_name,
        "date_of_birth": req.date_of_birth,
    });

    let response = state.kova.verify_identity(&key, payload).await.map_err(|e| match e {
        KovaError::Rejected { status, message, .. } if status < 500 => {
            AppError::unprocessable(message)
        }
        other => AppError::Upstream(other.message()),
    })?;

    let identity = unwrap_envelope(&response, &["identity"]);
    let reference = pick_str(identity, &["reference"]);
    let full_name = pick_str(identity, &["full_name", "name"]);
    let masked = pick_str(identity, &["id_number_masked", "masked_number"]);
    let verified = pick_str(identity, &["status"]).as_deref() == Some("verified")
        || response.get("success").and_then(|v| v.as_bool()) == Some(true);

    if !verified {
        return Err(AppError::unprocessable(
            "We could not verify those details. Check the number and try again.",
        ));
    }

    sqlx::query(
        "UPDATE users SET kyc_status = 'verified', kyc_reference = $1, kyc_full_name = $2,
                          kyc_id_type = $3, kyc_id_masked = $4, kyc_verified_at = now(),
                          updated_at = now()
         WHERE id = $5",
    )
    .bind(&reference)
    .bind(&full_name)
    .bind(&id_type)
    .bind(&masked)
    .bind(user.id)
    .execute(&state.db)
    .await?;

    audit(
        &state,
        Some(user.id),
        "kyc.verified",
        &headers,
        json!({ "id_type": id_type, "reference": reference }),
    )
    .await;

    let refreshed = auth.user(&state).await?;
    Ok(Json(KycStatus {
        status: refreshed.kyc_status,
        full_name: refreshed.kyc_full_name,
        id_type: refreshed.kyc_id_type,
        id_masked: refreshed.kyc_id_masked,
        reference: refreshed.kyc_reference,
        verified_at: refreshed.kyc_verified_at,
        can_create_ngn_account: true,
        can_create_usd_account: true,
        can_send_crypto: true,
        can_withdraw: true,
    }))
}

impl AppError {
    pub fn unprocessable(message: impl Into<String>) -> Self {
        AppError::Validation(message.into())
    }
}

#[allow(dead_code)]
fn unused_uuid() -> Uuid {
    Uuid::new_v4()
}
