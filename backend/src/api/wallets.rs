use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use crate::api::audit;
use crate::auth_user::Auth;
use crate::catalog;
use crate::error::{AppError, AppResult};
use crate::kovapay::KovaError;
use crate::models::{UserRow, WalletDto, WalletRow};
use crate::normalize::{as_array, pick_bool, pick_str, unwrap_envelope};
use crate::state::AppState;

#[derive(Debug, Serialize)]
pub struct Catalog {
    pub networks: &'static [catalog::NetworkInfo],
    pub assets: &'static [catalog::AssetInfo],
}

pub async fn catalog() -> Json<Catalog> {
    Json(Catalog { networks: catalog::NETWORKS, assets: catalog::ASSETS })
}

fn wallet_columns() -> &'static str {
    "id, kova_wallet_id, network, asset, token_standard, label, address, auto_convert, created_at"
}

pub async fn list_rows(state: &AppState, user_id: Uuid) -> AppResult<Vec<WalletRow>> {
    let sql = format!(
        "SELECT {} FROM wallets WHERE user_id = $1 ORDER BY created_at ASC",
        wallet_columns()
    );
    Ok(sqlx::query_as::<_, WalletRow>(&sql).bind(user_id).fetch_all(&state.db).await?)
}

/// Pulls the authoritative wallet list from KovaPay and folds it into the local
/// cache. Addresses only ever originate upstream, never from the client.
async fn sync(state: &AppState, user: &UserRow) -> AppResult<()> {
    let key = user.api_key(state)?;
    let payload = match state.kova.list_wallets(&key).await {
        Ok(value) => value,
        Err(KovaError::Rejected { status: 404, .. }) => return Ok(()),
        Err(e) => return Err(AppError::Upstream(e.message())),
    };

    for item in as_array(&payload, &["wallets"]) {
        let Some(kova_id) = pick_str(&item, &["ulid", "id", "wallet_id"]) else { continue };
        let network = pick_str(&item, &["network", "chain"]).unwrap_or_else(|| "ethereum".into());
        let Some(address) = pick_str(&item, &["address", "wallet_address", "deposit_address"]) else {
            continue;
        };
        // "token" names the specific asset (USDT on Ethereum). "asset" can carry
        // the network's native coin, so it must not win over the token.
        let asset = pick_str(&item, &["token", "asset_symbol", "asset", "symbol"])
            .map(|a| a.to_ascii_uppercase());
        let token_standard = pick_str(&item, &["token_standard", "standard"]);
        let label = pick_str(&item, &["label", "name"]).unwrap_or_else(|| {
            let symbol = catalog::asset_symbol_for(&network, asset.as_deref());
            match &token_standard {
                Some(std) => format!("{symbol} ({std})"),
                None => catalog::network(&network)
                    .map(|n| format!("{} ({})", n.native_name, n.name))
                    .unwrap_or_else(|| symbol),
            }
        });
        let auto_convert = pick_bool(&item, &["auto_convert"]).unwrap_or(false);

        sqlx::query(
            "INSERT INTO wallets (id, user_id, kova_wallet_id, network, asset, token_standard,
                                  label, address, auto_convert)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
             ON CONFLICT (user_id, kova_wallet_id) DO UPDATE
                SET address = EXCLUDED.address,
                    label = EXCLUDED.label,
                    auto_convert = EXCLUDED.auto_convert,
                    network = EXCLUDED.network,
                    asset = COALESCE(EXCLUDED.asset, wallets.asset),
                    token_standard = COALESCE(EXCLUDED.token_standard, wallets.token_standard)",
        )
        .bind(Uuid::new_v4())
        .bind(user.id)
        .bind(&kova_id)
        .bind(&network)
        .bind(&asset)
        .bind(&token_standard)
        .bind(&label)
        .bind(&address)
        .bind(auto_convert)
        .execute(&state.db)
        .await?;
    }
    Ok(())
}

pub async fn list(State(state): State<AppState>, auth: Auth) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    sync(&state, &user).await?;
    let rows = list_rows(&state, user.id).await?;
    let wallets: Vec<WalletDto> = rows.iter().map(WalletDto::from).collect();
    Ok(Json(json!({ "wallets": wallets })))
}

#[derive(Debug, Deserialize)]
pub struct CreateWalletRequest {
    pub network: String,
    #[serde(default)]
    pub asset: Option<String>,
    #[serde(default)]
    pub label: Option<String>,
    #[serde(default)]
    pub auto_convert: bool,
}

pub async fn create(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<CreateWalletRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    user.require_kyc()?;

    let network_id = req.network.trim().to_ascii_lowercase();
    let network = catalog::network(&network_id)
        .ok_or_else(|| AppError::validation("network", "Unsupported network."))?;

    let asset = req
        .asset
        .as_deref()
        .map(|a| a.trim().to_ascii_uppercase())
        .filter(|a| !a.is_empty());
    let token_standard = asset.as_ref().and_then(|symbol| {
        catalog::ASSETS
            .iter()
            .find(|a| a.symbol.eq_ignore_ascii_case(symbol) && a.network == network_id)
            .map(|a| a.token_standard.to_string())
    });
    if asset.is_some() && token_standard.is_none() {
        return Err(AppError::validation(
            "asset",
            "That asset is not supported on the selected network.",
        ));
    }

    let symbol = catalog::asset_symbol_for(&network_id, asset.as_deref());
    let label = req.label.unwrap_or_else(|| match &token_standard {
        Some(std) => format!("{symbol} ({std})"),
        None => format!("{} ({})", network.native_name, network.name),
    });

    let key = user.api_key(&state)?;
    // Only send the fields we have. Sending `"asset": null` makes KovaPay reject
    // the call ("The asset field must be a string"), which broke native wallets
    // such as BTC that have no token asset.
    let mut payload = json!({
        "network": network_id,
        "wallet_type": "deposit",
        "label": label,
        "auto_convert": req.auto_convert,
    });
    if let Some(asset) = asset.as_deref() {
        payload["asset"] = json!(asset);
    }
    if let Some(standard) = token_standard.as_deref() {
        payload["token_standard"] = json!(standard);
    }

    let response = state.kova.create_wallet(&key, payload).await.map_err(|e| match e {
        KovaError::Rejected { status, message, .. } if status < 500 => {
            AppError::unprocessable(message)
        }
        other => AppError::Upstream(other.message()),
    })?;

    // Cache the new wallet immediately so the UI can show it without a reload.
    let _ = sync(&state, &user).await;
    let created_id = pick_str(unwrap_envelope(&response, &["wallet"]), &["ulid", "id", "wallet_id"]);

    // Trust the asset the user picked: the upstream list sometimes reports the
    // network's native coin while the wallet itself is a token address.
    if let Some(id) = created_id.as_deref() {
        let _ = sqlx::query(
            "UPDATE wallets SET network = $1, asset = $2, token_standard = $3
              WHERE user_id = $4 AND kova_wallet_id = $5",
        )
        .bind(&network_id)
        .bind(&asset)
        .bind(&token_standard)
        .bind(user.id)
        .bind(id)
        .execute(&state.db)
        .await;
    }

    let mut rows = list_rows(&state, user.id).await?;

    // If provider returned a wallet but sync/readback was delayed, persist a local fallback.
    if created_id.is_some() && !rows.iter().any(|w| Some(&w.kova_wallet_id) == created_id.as_ref()) {
        let body = unwrap_envelope(&response, &["wallet"]);
        let fallback_id = created_id.clone().unwrap_or_default();
        let address = pick_str(body, &["address", "wallet_address", "deposit_address"]);
        if !fallback_id.is_empty() {
            if let Some(address) = address {
                let label = pick_str(body, &["label", "name"]).unwrap_or_else(|| {
                    match &token_standard {
                        Some(std) => format!("{symbol} ({std})"),
                        None => catalog::network(&network_id)
                            .map(|n| format!("{} ({})", n.native_name, n.name))
                            .unwrap_or_else(|| symbol.clone()),
                    }
                });
                let auto_convert = pick_bool(body, &["auto_convert"]).unwrap_or(req.auto_convert);
                let _ = sqlx::query(
                    "INSERT INTO wallets (id, user_id, kova_wallet_id, network, asset, token_standard,
                                          label, address, auto_convert)
                     VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
                     ON CONFLICT (user_id, kova_wallet_id) DO UPDATE
                        SET address = EXCLUDED.address,
                            label = EXCLUDED.label,
                            auto_convert = EXCLUDED.auto_convert,
                            network = EXCLUDED.network,
                            asset = EXCLUDED.asset,
                            token_standard = EXCLUDED.token_standard",
                )
                .bind(Uuid::new_v4())
                .bind(user.id)
                .bind(&fallback_id)
                .bind(&network_id)
                .bind(&asset)
                .bind(&token_standard)
                .bind(&label)
                .bind(&address)
                .bind(auto_convert)
                .execute(&state.db)
                .await;
                rows = list_rows(&state, user.id).await?;
            }
        }
    }

    let created = rows
        .iter()
        .find(|w| {
            created_id
                .as_ref()
                .map(|id| id == &w.kova_wallet_id)
                .unwrap_or(false)
        })
        .or_else(|| {
            rows.iter().rev().find(|w| {
                w.network == network_id
                    && asset
                        .as_ref()
                        .map(|a| w.asset.as_deref() == Some(a.as_str()))
                        .unwrap_or(true)
            })
        })
        .or_else(|| rows.last())
        .map(WalletDto::from);

    audit(
        &state,
        Some(user.id),
        "wallet.created",
        &headers,
        json!({ "network": network_id, "asset": symbol }),
    )
    .await;

    match created {
        Some(wallet) => Ok(Json(json!({ "wallet": wallet }))),
        None => {
            // Upstream accepted creation but no cached row yet; ask client to refresh.
            Ok(Json(json!({
                "wallet": null,
                "created": true,
                "message": "Wallet created. Refreshing your wallet list."
            })))
        }
    }
}

pub async fn remove(
    State(state): State<AppState>,
    auth: Auth,
    Path(wallet_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    user.require_kyc()?;
    let row: Option<(String,)> =
        sqlx::query_as("SELECT kova_wallet_id FROM wallets WHERE id = $1 AND user_id = $2")
            .bind(wallet_id)
            .bind(user.id)
            .fetch_optional(&state.db)
            .await?;
    let Some((kova_id,)) = row else {
        return Err(AppError::NotFound("Wallet not found."));
    };
    let key = user.api_key(&state)?;
    state.kova.delete_wallet(&key, &kova_id).await.map_err(|e| match e {
        KovaError::Rejected { status: 404, .. } => AppError::NotFound("Wallet not found."),
        other => AppError::Upstream(other.message()),
    })?;
    sqlx::query("DELETE FROM wallets WHERE id = $1").bind(wallet_id).execute(&state.db).await?;
    Ok(Json(json!({ "success": true })))
}

pub async fn balance(
    State(state): State<AppState>,
    auth: Auth,
    Path(wallet_id): Path<Uuid>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    let row: Option<WalletRow> = sqlx::query_as(&format!(
        "SELECT {} FROM wallets WHERE id = $1 AND user_id = $2",
        wallet_columns()
    ))
    .bind(wallet_id)
    .bind(user.id)
    .fetch_optional(&state.db)
    .await?;
    let Some(wallet) = row else {
        return Err(AppError::NotFound("Wallet not found."));
    };
    let key = user.api_key(&state)?;
    let payload = state
        .kova
        .wallet_balance(&key, &wallet.kova_wallet_id, wallet.asset.as_deref())
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;

    let balance = pick_str(&payload, &["balance", "available"]).unwrap_or_else(|| "0".into());
    Ok(Json(json!({
        "wallet_id": wallet.id,
        "asset": catalog::asset_symbol_for(&wallet.network, wallet.asset.as_deref()),
        "balance": balance,
        "network": wallet.network,
    })))
}
