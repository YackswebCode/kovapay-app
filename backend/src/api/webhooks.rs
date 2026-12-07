use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use axum::Json;
use hmac::{Hmac, Mac};
use serde_json::{json, Value};
use sha2::Sha256;
use uuid::Uuid;

use crate::normalize::{pick_f64, pick_str, unwrap_envelope};
use crate::state::AppState;

type HmacSha256 = Hmac<Sha256>;

fn verify_signature(secret: &str, body: &[u8], signature: &str) -> bool {
    let Ok(mut mac) = HmacSha256::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body);
    let expected_hex = hex::encode(mac.finalize().into_bytes());
    let provided = signature
        .trim()
        .trim_start_matches("sha256=")
        .trim_start_matches("t=0,v1=")
        .to_ascii_lowercase();
    crate::security::ct_eq(&expected_hex, &provided)
}

fn header_value<'a>(headers: &'a HeaderMap, names: &[&str]) -> Option<&'a str> {
    names
        .iter()
        .find_map(|name| headers.get(*name).and_then(|v| v.to_str().ok()))
}

/// KovaPay signs every delivery. Unsigned or mismatched payloads are stored for
/// forensics but never acted on.
pub async fn receive(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let signature = header_value(
        &headers,
        &["x-kovapay-signature", "x-kovapay-signature-256", "x-signature"],
    )
    .map(str::to_string);

    let signature_valid = match (&state.cfg.kova_webhook_secret, &signature) {
        (Some(secret), Some(sig)) => verify_signature(secret, &body, sig),
        (None, _) => {
            tracing::warn!("KOVAPAY_WEBHOOK_SECRET is not set - rejecting delivery");
            false
        }
        _ => false,
    };

    let payload: Value = serde_json::from_slice(&body).unwrap_or_else(|_| json!({ "raw": String::from_utf8_lossy(&body) }));
    let event_type = pick_str(&payload, &["event", "type"]).unwrap_or_else(|| "unknown".into());
    let data = unwrap_envelope(&payload, &["data"]);

    let kova_ulid = pick_str(data, &["user_ulid", "merchant_ulid", "account_ulid"]);

    let mut user_id = None;
    if let Some(ulid) = &kova_ulid {
        if let Ok(Some((id,))) =
            sqlx::query_as::<_, (Uuid,)>("SELECT id FROM users WHERE kova_user_ulid = $1")
                .bind(ulid)
                .fetch_optional(&state.db)
                .await
        {
            user_id = Some(id);
        }
    }

    let _ = sqlx::query(
        "INSERT INTO webhook_events (id, event_type, signature_valid, user_id, payload)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::new_v4())
    .bind(&event_type)
    .bind(signature_valid)
    .bind(user_id)
    .bind(&payload)
    .execute(&state.db)
    .await;

    if !signature_valid {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "invalid_signature" })),
        ));
    }

    if let Some(user_id) = user_id {
        let amount = pick_f64(data, &["amount", "naira_amount", "settled_amount"]);
        let reference = pick_str(data, &["reference", "tx_reference", "deposit_reference"]);

        if event_type.starts_with("deposit") {
            if let (Some(amount), Some(reference)) = (amount, reference.clone()) {
                let _ = sqlx::query(
                    "INSERT INTO transactions (id, user_id, kind, status, amount, currency, reference,
                                               counterparty, description, metadata, occurred_at)
                     VALUES ($1, $2, 'deposit', 'completed', $3, 'NGN', $4, $5, $6, $7, now())
                     ON CONFLICT (user_id, reference) DO NOTHING",
                )
                .bind(Uuid::new_v4())
                .bind(user_id)
                .bind(
                    <sqlx::types::BigDecimal as std::str::FromStr>::from_str(&format!("{amount:.2}"))
                        .unwrap_or_default(),
                )
                .bind(&reference)
                .bind(pick_str(data, &["sender_name", "payer_name"]))
                .bind("Crypto deposit settled".to_string())
                .bind(json!({ "event": event_type }))
                .execute(&state.db)
                .await;
            }
        }

        notify(
            &state,
            user_id,
            &event_type,
            pick_f64(data, &["amount", "naira_amount"]),
        )
        .await;
    }

    Ok((StatusCode::OK, Json(json!({ "received": true }))))
}

async fn notify(state: &AppState, user_id: Uuid, event_type: &str, amount: Option<f64>) {
    if !state.push.is_enabled() {
        return;
    }
    let tokens: Vec<(String,)> = sqlx::query_as("SELECT push_token FROM devices WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let (title, body) = match event_type {
        e if e.starts_with("deposit") => (
            "Money received",
            match amount {
                Some(value) => format!("₦{} just landed in your naira balance.", crate::normalize::money_string(value, 2)),
                None => "A deposit has settled in your naira balance.".to_string(),
            },
        ),
        e if e.starts_with("withdrawal") => (
            "Payout update",
            "Your bank payout status has changed.".to_string(),
        ),
        e if e.starts_with("crypto") || e.starts_with("transaction") => (
            "Transaction update",
            "There is an update on your transfer.".to_string(),
        ),
        _ => ("KovaPay", "New activity on your account.".to_string()),
    };

    let mut data = std::collections::HashMap::new();
    data.insert("event".to_string(), event_type.to_string());
    data.insert("route".to_string(), "activity".to_string());

    for (token,) in tokens {
        if let Err(e) = state.push.notify(&token, title, &body, data.clone()).await {
            tracing::warn!(error = %e, "push delivery failed");
        }
    }
}
