//! In-app notifications.
//!
//! Every money movement, identity event and security event writes one row here
//! and, when FCM is configured, also sends a push. The admin endpoint lets the
//! platform send an update to every active customer.

use std::collections::HashMap;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::FromRow;
use uuid::Uuid;

use crate::api::audit;
use crate::auth_user::Auth;
use crate::error::{AppError, AppResult};
use crate::state::AppState;

#[derive(Debug, Clone, Serialize, FromRow)]
pub struct NotificationDto {
    pub id: Uuid,
    pub kind: String,
    pub title: String,
    pub body: String,
    pub data: Value,
    pub read_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Writes a notification, then pushes it to every registered device.
/// Best-effort: a push failure never fails the action that triggered it.
pub async fn notify_user(
    state: &AppState,
    user_id: Uuid,
    kind: &str,
    title: &str,
    body: &str,
    data: Value,
) {
    let id = Uuid::new_v4();
    let result = sqlx::query(
        "INSERT INTO notifications (id, user_id, kind, title, body, data)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(user_id)
    .bind(kind)
    .bind(title)
    .bind(body)
    .bind(&data)
    .execute(&state.db)
    .await;
    if let Err(e) = result {
        tracing::warn!(error = %e, kind, "could not store notification");
    }

    if !state.push.is_enabled() {
        return;
    }
    let tokens: Vec<(String,)> = sqlx::query_as("SELECT push_token FROM devices WHERE user_id = $1")
        .bind(user_id)
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    let mut payload: HashMap<String, String> = HashMap::new();
    payload.insert("route".to_string(), "notifications".to_string());
    payload.insert("notification_id".to_string(), id.to_string());
    payload.insert("kind".to_string(), kind.to_string());

    for (token,) in tokens {
        if let Err(e) = state.push.notify(&token, title, body, payload.clone()).await {
            tracing::warn!(error = %e, "push delivery failed");
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct NotificationPage {
    pub items: Vec<NotificationDto>,
    pub unread: i64,
    pub has_more: bool,
}

pub async fn list(
    State(state): State<AppState>,
    auth: Auth,
    Query(page): Query<PageQuery>,
) -> AppResult<Json<NotificationPage>> {
    let limit = page.limit.unwrap_or(30).clamp(1, 100);
    let offset = page.offset.unwrap_or(0).max(0);

    let mut rows: Vec<NotificationDto> = sqlx::query_as(
        "SELECT id, kind, title, body, data, read_at, created_at
         FROM notifications WHERE user_id = $1
         ORDER BY created_at DESC LIMIT $2 OFFSET $3",
    )
    .bind(auth.user_id)
    .bind(limit + 1)
    .bind(offset)
    .fetch_all(&state.db)
    .await?;

    let has_more = rows.len() as i64 > limit;
    rows.truncate(limit as usize);

    let unread: (i64,) = sqlx::query_as(
        "SELECT count(*) FROM notifications WHERE user_id = $1 AND read_at IS NULL",
    )
    .bind(auth.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(NotificationPage { items: rows, unread: unread.0, has_more }))
}

pub async fn mark_read(
    State(state): State<AppState>,
    auth: Auth,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    sqlx::query(
        "UPDATE notifications SET read_at = now()
         WHERE id = $1 AND user_id = $2 AND read_at IS NULL",
    )
    .bind(id)
    .bind(auth.user_id)
    .execute(&state.db)
    .await?;
    Ok(Json(json!({ "success": true })))
}

pub async fn mark_all_read(State(state): State<AppState>, auth: Auth) -> AppResult<Json<Value>> {
    sqlx::query("UPDATE notifications SET read_at = now() WHERE user_id = $1 AND read_at IS NULL")
        .bind(auth.user_id)
        .execute(&state.db)
        .await?;
    Ok(Json(json!({ "success": true })))
}

// ─── Admin broadcast ────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct BroadcastRequest {
    pub title: String,
    pub body: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub data: Option<Value>,
}

fn admin_token(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-admin-token")
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim().to_string())
}

/// `POST /v1/admin/notifications` — sends one notification to every active user.
/// Protected by the `ADMIN_TOKEN` environment value.
pub async fn broadcast(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<BroadcastRequest>,
) -> AppResult<Json<Value>> {
    let expected = state
        .cfg
        .admin_token
        .clone()
        .ok_or(AppError::NotFound("Not available."))?;
    let provided = admin_token(&headers).unwrap_or_default();
    if !crate::security::ct_eq(&expected, &provided) {
        return Err(AppError::Unauthorized("Admin token is not valid."));
    }
    let title = req.title.trim();
    let body = req.body.trim();
    if title.is_empty() || body.is_empty() {
        return Err(AppError::validation("title", "Title and body are required."));
    }
    let kind = req.kind.clone().unwrap_or_else(|| "system".into());

    let users: Vec<(Uuid,)> = sqlx::query_as("SELECT id FROM users WHERE status = 'active'")
        .fetch_all(&state.db)
        .await
        .unwrap_or_default();

    for (user_id,) in &users {
        notify_user(
            &state,
            *user_id,
            &kind,
            title,
            body,
            req.data.clone().unwrap_or_else(|| json!({})),
        )
        .await;
    }

    audit(
        &state,
        None,
        "notifications.broadcast",
        &headers,
        json!({ "kind": kind, "recipients": users.len() }),
    )
    .await;

    Ok(Json(json!({ "success": true, "recipients": users.len() })))
}
