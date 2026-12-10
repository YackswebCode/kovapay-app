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
use crate::models::UserRow;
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
    /// The provider needs a BVN to open a naira or USD account, even when the
    /// customer verified with a NIN. These fields drive the profile screen.
    pub bvn_masked: Option<String>,
    pub bvn_verified_at: Option<DateTime<Utc>>,
    pub has_bvn: bool,
    pub nin_masked: Option<String>,
    pub nin_verified_at: Option<DateTime<Utc>>,
    pub has_nin: bool,
    pub can_create_ngn_account: bool,
    pub can_create_usd_account: bool,
    pub can_send_crypto: bool,
    pub can_withdraw: bool,
}

impl KycStatus {
    pub fn from_user(user: &UserRow) -> Self {
        let verified = user.is_kyc_verified();
        let needs_bvn = verified && !user.has_bvn();
        Self {
            status: user.kyc_status.clone(),
            full_name: user.kyc_full_name.clone(),
            id_type: user.kyc_id_type.clone(),
            id_masked: user.kyc_id_masked.clone(),
            reference: user.kyc_reference.clone(),
            verified_at: user.kyc_verified_at,
            bvn_masked: user.kyc_bvn_masked.clone(),
            bvn_verified_at: user.kyc_bvn_verified_at,
            has_bvn: user.has_bvn(),
            nin_masked: user.kyc_nin_masked.clone(),
            nin_verified_at: user.kyc_nin_verified_at,
            has_nin: user.kyc_nin_masked.is_some(),
            can_create_ngn_account: verified && !needs_bvn,
            can_create_usd_account: verified && !needs_bvn,
            can_send_crypto: verified,
            can_withdraw: verified,
        }
    }
}

pub async fn status(State(state): State<AppState>, auth: Auth) -> AppResult<Json<KycStatus>> {
    let user = auth.user(&state).await?;
    Ok(Json(KycStatus::from_user(&user)))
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

fn normalize_id_type(raw: &str) -> AppResult<String> {
    let id_type = raw.trim().to_ascii_lowercase();
    if !matches!(id_type.as_str(), "bvn" | "nin" | "vnin") {
        return Err(AppError::validation("id_type", "Choose BVN, NIN or vNIN."));
    }
    Ok(id_type)
}

fn normalize_id_number(id_type: &str, raw: &str) -> AppResult<String> {
    let number: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let valid = match id_type {
        "bvn" | "nin" => number.len() == 11 && number.chars().all(|c| c.is_ascii_digit()),
        _ => number.len() == 16,
    };
    if !valid {
        return Err(AppError::validation(
            "id_number",
            if id_type == "vnin" { "vNIN must be 16 characters." } else { "Enter the 11-digit number." },
        ));
    }
    Ok(number)
}

/// Calls the provider once and returns `(reference, full_name, masked)`.
async fn verify_with_provider(
    state: &AppState,
    user: &UserRow,
    id_type: &str,
    number: &str,
    first_name: Option<String>,
    last_name: Option<String>,
    date_of_birth: Option<String>,
) -> AppResult<(Option<String>, Option<String>, Option<String>)> {
    let key = user.api_key(state)?;
    let payload = json!({
        "id_type": id_type,
        "id_number": number,
        "verification_consent": true,
        "first_name": first_name,
        "last_name": last_name,
        "date_of_birth": date_of_birth,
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
    Ok((reference, full_name, masked))
}

/// Stores the sealed ID number on the matching column so account creation can
/// send it again without asking the customer to retype it.
async fn remember_number(
    state: &AppState,
    user_id: Uuid,
    id_type: &str,
    number: &str,
    masked: &Option<String>,
) -> AppResult<()> {
    let sealed = crate::security::seal(number, &state.cfg.encryption_key)?;
    let column = match id_type {
        "bvn" => "kyc_bvn",
        "nin" | "vnin" => "kyc_nin",
        _ => return Ok(()),
    };
    let sql = format!(
        "UPDATE users SET {column}_ciphertext = $1, {column}_masked = $2,
                          {column}_verified_at = now(), updated_at = now()
         WHERE id = $3"
    );
    sqlx::query(&sql)
        .bind(&sealed)
        .bind(masked)
        .bind(user_id)
        .execute(&state.db)
        .await?;
    Ok(())
}

pub async fn verify(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<VerifyIdentityRequest>,
) -> AppResult<Json<KycStatus>> {
    let user = auth.user(&state).await?;
    let id_type = normalize_id_type(&req.id_type)?;
    let number = normalize_id_number(&id_type, &req.id_number)?;
    if !req.verification_consent {
        return Err(AppError::validation(
            "verification_consent",
            "Consent is required to verify your identity.",
        ));
    }
    if user.is_kyc_verified() {
        return Err(AppError::Conflict("Your identity is already verified.".into()));
    }

    let (reference, full_name, masked) = verify_with_provider(
        &state,
        &user,
        &id_type,
        &number,
        req.first_name,
        req.last_name,
        req.date_of_birth,
    )
    .await?;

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

    remember_number(&state, user.id, &id_type, &number, &masked).await?;

    audit(
        &state,
        Some(user.id),
        "kyc.verified",
        &headers,
        json!({ "id_type": id_type, "reference": reference }),
    )
    .await;

    crate::api::notifications::notify_user(
        &state,
        user.id,
        "identity",
        "Identity verified",
        "Your identity is verified. You can now open naira and USD accounts.",
        json!({ "route": "notifications" }),
    )
    .await;

    let refreshed = auth.user(&state).await?;
    Ok(Json(KycStatus::from_user(&refreshed)))
}

/// `POST /v1/kyc/identities` — adds or replaces a BVN or NIN after the account
/// is already verified. This is how a customer who verified with a NIN adds the
/// BVN the provider requires for naira and USD accounts.
#[derive(Debug, Deserialize)]
pub struct AddIdentityRequest {
    pub id_type: String,
    pub id_number: String,
    #[serde(default)]
    pub verification_consent: bool,
}

pub async fn add_identity(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<AddIdentityRequest>,
) -> AppResult<Json<KycStatus>> {
    let user = auth.user(&state).await?;
    let id_type = normalize_id_type(&req.id_type)?;
    if id_type == "vnin" {
        return Err(AppError::validation(
            "id_type",
            "Add a BVN or NIN. The vNIN cannot be used for accounts.",
        ));
    }
    let number = normalize_id_number(&id_type, &req.id_number)?;
    if !req.verification_consent {
        return Err(AppError::validation(
            "verification_consent",
            "Consent is required to verify your identity.",
        ));
    }
    let already = match id_type.as_str() {
        "bvn" => user.has_bvn(),
        _ => user.kyc_nin_masked.is_some(),
    };
    if already {
        return Err(AppError::Conflict(format!(
            "Your {} is already verified.",
            id_type.to_uppercase()
        )));
    }

    let (reference, full_name, masked) =
        verify_with_provider(&state, &user, &id_type, &number, None, None, None).await?;

    remember_number(&state, user.id, &id_type, &number, &masked).await?;

    // A customer who was never verified gets promoted on this first success.
    if !user.is_kyc_verified() {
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
    }

    audit(
        &state,
        Some(user.id),
        "kyc.identity_added",
        &headers,
        json!({ "id_type": id_type, "reference": reference }),
    )
    .await;

    crate::api::notifications::notify_user(
        &state,
        user.id,
        "identity",
        &format!("{} added", id_type.to_uppercase()),
        &format!(
            "Your {} is verified on your account. You can now open naira and USD accounts.",
            id_type.to_uppercase()
        ),
        json!({ "route": "notifications" }),
    )
    .await;

    let refreshed = auth.user(&state).await?;
    Ok(Json(KycStatus::from_user(&refreshed)))
}

impl AppError {
    pub fn unprocessable(message: impl Into<String>) -> Self {
        AppError::Validation(message.into())
    }
}
