use std::collections::HashMap;
use std::str::FromStr;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::types::BigDecimal;
use uuid::Uuid;

use crate::api::{amount_to_f64, audit, client_ip, idempotency_key, parse_amount};
use crate::auth_user::{Approval, Auth};
use crate::catalog;
use crate::error::{AppError, AppResult};
use crate::kovapay::KovaError;
use crate::models::{ProfileDto, TransactionDto, TransactionRow, VirtualAccountDto, VirtualAccountRow, WalletDto};
use crate::normalize::{as_array, money_string, pick_f64, pick_str, unwrap_envelope};
use crate::security::{self, sha256_hex};
use crate::state::AppState;

fn tx_columns() -> &'static str {
    "id, kind, status, amount, currency, asset, network, reference, counterparty, description, occurred_at"
}

async fn recent_transactions(state: &AppState, user_id: Uuid, limit: i64, offset: i64) -> AppResult<Vec<TransactionRow>> {
    let sql = format!(
        "SELECT {} FROM transactions WHERE user_id = $1
         ORDER BY occurred_at DESC LIMIT $2 OFFSET $3",
        tx_columns()
    );
    Ok(sqlx::query_as::<_, TransactionRow>(&sql)
        .bind(user_id)
        .bind(limit)
        .bind(offset)
        .fetch_all(&state.db)
        .await?)
}

#[allow(clippy::too_many_arguments)]
async fn record_transaction(
    state: &AppState,
    user_id: Uuid,
    kind: &str,
    status: &str,
    amount: &str,
    currency: &str,
    asset: Option<&str>,
    network: Option<&str>,
    reference: &str,
    counterparty: Option<&str>,
    description: Option<&str>,
    metadata: Value,
) -> AppResult<()> {
    let amount = BigDecimal::from_str(amount).unwrap_or_else(|_| BigDecimal::from(0));
    sqlx::query(
        "INSERT INTO transactions (id, user_id, kind, status, amount, currency, asset, network,
                                   reference, counterparty, description, metadata, occurred_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, now())
         ON CONFLICT (user_id, reference) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(kind)
    .bind(status)
    .bind(amount)
    .bind(currency)
    .bind(asset)
    .bind(network)
    .bind(reference)
    .bind(counterparty)
    .bind(description)
    .bind(metadata)
    .execute(&state.db)
    .await?;
    Ok(())
}

async fn ledger_snapshot(state: &AppState, user: &crate::models::UserRow) -> AppResult<(String, String)> {
    let key = user.api_key(state)?;
    let payload = state
        .kova
        .ledger_balance(&key, "NGN")
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;
    let available = pick_f64(&payload, &["available", "balance"]).unwrap_or(0.0);
    let balance = pick_f64(&payload, &["balance", "available"]).unwrap_or(available);
    Ok((money_string(balance, 2), money_string(available, 2)))
}

// ─── Ledger & activity ──────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct LedgerView {
    pub currency: String,
    pub balance: String,
    pub available: String,
    pub entries: Vec<TransactionDto>,
}

pub async fn ledger(State(state): State<AppState>, auth: Auth) -> AppResult<Json<LedgerView>> {
    let user = auth.user(&state).await?;
    let (balance, available) = ledger_snapshot(&state, &user).await?;
    let rows = recent_transactions(&state, user.id, 20, 0).await?;
    Ok(Json(LedgerView {
        currency: "NGN".into(),
        balance,
        available,
        entries: rows.iter().map(TransactionDto::from).collect(),
    }))
}

#[derive(Debug, Deserialize)]
pub struct PageQuery {
    #[serde(default)]
    pub limit: Option<i64>,
    #[serde(default)]
    pub offset: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct TransactionPage {
    pub items: Vec<TransactionDto>,
    pub has_more: bool,
}

pub async fn transactions(
    State(state): State<AppState>,
    auth: Auth,
    Query(page): Query<PageQuery>,
) -> AppResult<Json<TransactionPage>> {
    let limit = page.limit.unwrap_or(25).clamp(1, 100);
    let offset = page.offset.unwrap_or(0).max(0);
    let mut rows = recent_transactions(&state, auth.user_id, limit + 1, offset).await?;
    let has_more = rows.len() as i64 > limit;
    rows.truncate(limit as usize);
    Ok(Json(TransactionPage {
        items: rows.iter().map(TransactionDto::from).collect(),
        has_more,
    }))
}

#[derive(Debug, Serialize)]
pub struct Dashboard {
    pub profile: ProfileDto,
    pub kyc_required: bool,
    pub ledger: LedgerView,
    pub wallets: Vec<WalletDto>,
    pub virtual_accounts: Vec<VirtualAccountDto>,
    pub recent: Vec<TransactionDto>,
}

pub async fn dashboard(State(state): State<AppState>, auth: Auth) -> AppResult<Json<Dashboard>> {
    let user = auth.user(&state).await?;

    // A payment-provider hiccup must not blank the home screen, so the ledger
    // falls back to the last known zero rather than failing the whole request.
    let (balance, available) = match ledger_snapshot(&state, &user).await {
        Ok(values) => values,
        Err(e) => {
            tracing::warn!(error = %e, "ledger balance unavailable");
            ("0.00".into(), "0.00".into())
        }
    };

    let wallet_rows = crate::api::wallets::list_rows(&state, user.id).await?;
    let accounts: Vec<VirtualAccountRow> = sqlx::query_as(
        "SELECT id, account_reference, account_number, account_name, bank_name, bank_code,
                currency, status, created_at
         FROM virtual_accounts WHERE user_id = $1 ORDER BY currency ASC",
    )
    .bind(user.id)
    .fetch_all(&state.db)
    .await?;
    let recent = recent_transactions(&state, user.id, 8, 0).await?;

    let mut virtual_accounts: Vec<VirtualAccountDto> = accounts.iter().map(VirtualAccountDto::from).collect();
    virtual_accounts.sort_by_key(|a| a.sort);

    Ok(Json(Dashboard {
        profile: ProfileDto::from_user(&user),
        kyc_required: !user.is_kyc_verified(),
        ledger: LedgerView {
            currency: "NGN".into(),
            balance,
            available,
            entries: recent.iter().take(5).map(TransactionDto::from).collect(),
        },
        wallets: wallet_rows.iter().map(WalletDto::from).collect(),
        virtual_accounts,
        recent: recent.iter().map(TransactionDto::from).collect(),
    }))
}

// ─── Crypto ─────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct QuoteQuery {
    pub asset: String,
    #[serde(default)]
    pub amount: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Quote {
    pub from_asset: String,
    pub to_currency: String,
    pub rate: String,
    pub amount: String,
    pub naira_value: String,
    pub fee: String,
    pub total_naira: String,
}

pub async fn quote(
    State(state): State<AppState>,
    auth: Auth,
    Query(query): Query<QuoteQuery>,
) -> AppResult<Json<Quote>> {
    let user = auth.user(&state).await?;
    let asset = query.asset.trim().to_ascii_uppercase();
    let to = query.to.unwrap_or_else(|| "NGN".into()).to_ascii_uppercase();
    if to != "NGN" {
        return Err(AppError::validation("to", "Only NGN quotes are supported."));
    }
    let amount = query.amount.unwrap_or_else(|| "1".into());
    parse_amount(&amount, "amount")?;

    let key = user.api_key(&state)?;
    let payload = state
        .kova
        .estimate(&key, &asset, &to, &amount)
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;

    let rate = pick_f64(&payload, &["rate", "exchange_rate"]).unwrap_or(0.0);
    let converted = pick_f64(&payload, &["converted_amount", "amount_to", "to_amount"])
        .unwrap_or_else(|| amount_to_f64(&parse_amount(&amount, "amount").unwrap_or_default()) * rate);
    let fee = pick_f64(&payload, &["fee", "charges"]).unwrap_or(0.0);

    Ok(Json(Quote {
        from_asset: asset,
        to_currency: to,
        rate: money_string(rate, 2),
        amount: amount.clone(),
        naira_value: money_string(converted, 2),
        fee: money_string(fee, 2),
        total_naira: money_string(converted + fee, 2),
    }))
}

#[derive(Debug, Deserialize)]
pub struct SendCryptoRequest {
    pub network: String,
    #[serde(default)]
    pub asset: Option<String>,
    pub destination_address: String,
    pub amount: String,
    #[serde(default)]
    pub note: Option<String>,
}

// ─── Idempotency helpers ────────────────────────────────────────────────────

async fn replay_or_start(
    state: &AppState,
    user_id: Uuid,
    endpoint: &str,
    key: &str,
    request_hash: &str,
) -> AppResult<Option<Value>> {
    let existing: Option<(String, Value)> = sqlx::query_as(
        "SELECT request_hash, response FROM idempotency_keys
         WHERE user_id = $1 AND endpoint = $2 AND key = $3",
    )
    .bind(user_id)
    .bind(endpoint)
    .bind(key)
    .fetch_optional(&state.db)
    .await?;

    match existing {
        Some((hash, response)) if hash == request_hash => Ok(Some(response)),
        Some(_) => Err(AppError::Conflict(
            "That idempotency key was already used for a different request.".into(),
        )),
        None => Ok(None),
    }
}

async fn remember(
    state: &AppState,
    user_id: Uuid,
    endpoint: &str,
    key: &str,
    request_hash: &str,
    response: &Value,
) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO idempotency_keys (id, user_id, endpoint, key, request_hash, status_code, response)
         VALUES ($1, $2, $3, $4, $5, 200, $6)
         ON CONFLICT (user_id, endpoint, key) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(user_id)
    .bind(endpoint)
    .bind(key)
    .bind(request_hash)
    .bind(response)
    .execute(&state.db)
    .await?;
    Ok(())
}

pub async fn send_crypto(
    State(state): State<AppState>,
    auth: Auth,
    approval: Approval,
    headers: HeaderMap,
    Json(req): Json<SendCryptoRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    user.require_kyc()?;
    user.require_pin()?;
    state.limits.money.check(format!("send:{}", user.id))?;

    if approval.user_id != user.id {
        return Err(AppError::Unauthorized("Approval does not belong to this session."));
    }

    let network_id = req.network.trim().to_ascii_lowercase();
    catalog::network(&network_id)
        .ok_or_else(|| AppError::validation("network", "Unsupported network."))?;
    let destination = req.destination_address.trim().to_string();
    if !catalog::address_looks_valid(&network_id, &destination) {
        return Err(AppError::validation(
            "destination_address",
            "That address does not look valid for the selected network.",
        ));
    }
    let amount = parse_amount(&req.amount, "amount")?;
    let symbol = catalog::asset_symbol_for(&network_id, req.asset.as_deref());

    // The network fee is paid from the naira ledger, so the transfer needs a
    // quote first — this also gives the app the exact figure it showed the user.
    let key = user.api_key(&state)?;
    let quote_value = state
        .kova
        .estimate(&key, &symbol, "NGN", &amount.to_string())
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;
    let naira_needed = pick_f64(&quote_value, &["converted_amount", "amount_to"]).unwrap_or(0.0)
        + pick_f64(&quote_value, &["fee", "charges"]).unwrap_or(0.0);

    let (_, available) = ledger_snapshot(&state, &user).await?;
    if naira_needed > from_str_f64(&available) {
        return Err(AppError::Conflict(format!(
            "Your naira balance cannot cover this transfer (₦{}). Top up or receive crypto first.",
            money_string(naira_needed, 2)
        )));
    }

    let idem = idempotency_key(&headers)?;
    let request_hash = sha256_hex(&serde_json::to_string(&json!({
        "network": network_id,
        "asset": symbol,
        "destination": destination,
        "amount": amount.to_string(),
    })).unwrap_or_default());

    if let Some(previous) = replay_or_start(&state, user.id, "crypto.send", &idem, &request_hash).await? {
        return Ok(Json(previous));
    }

    let payload = json!({
        "network": network_id,
        "destination_address": destination,
        "token": symbol,
        "amount": amount.to_string(),
        "is_test": state.cfg.kova_env == crate::config::KovaEnv::Sandbox,
    });

    let response = state.kova.send_crypto(&key, payload, &idem).await.map_err(|e| match e {
        KovaError::Rejected { status, message, .. } if status < 500 => AppError::unprocessable(message),
        other => AppError::Upstream(other.message()),
    })?;

    // The approval is only burned after the provider accepted the transfer.
    approval.consume(&state).await?;

    let tx = unwrap_envelope(&response, &["transaction"]);
    let reference = pick_str(tx, &["reference", "tx_reference"])
        .unwrap_or_else(|| format!("kpy_{}", &idem[..12.min(idem.len())]));
    let status = pick_str(tx, &["status"]).unwrap_or_else(|| "processing".into());

    record_transaction(
        &state,
        user.id,
        "crypto_send",
        &status,
        &amount.to_string(),
        "NGN",
        Some(&symbol),
        Some(&network_id),
        &reference,
        Some(&short_address(&destination)),
        req.note.as_deref(),
        json!({
            "destination": destination,
            "naira_value": money_string(naira_needed, 2),
            "rate": pick_f64(&quote_value, &["rate"]),
        }),
    )
    .await?;

    audit(
        &state,
        Some(user.id),
        "crypto.sent",
        &headers,
        json!({ "network": network_id, "asset": symbol, "reference": reference }),
    )
    .await;

    crate::api::notifications::notify_user(
        &state,
        user.id,
        "crypto_send",
        "Crypto sent",
        &format!("{} {} is on its way to {}.", amount, symbol, short_address(&destination)),
        json!({ "reference": reference, "network": network_id, "asset": symbol }),
    )
    .await;

    let result = json!({
        "success": true,
        "transaction": {
            "reference": reference,
            "status": status,
            "amount": amount.to_string(),
            "asset": symbol,
            "network": network_id,
            "destination": destination,
        },
        "quote": {
            "naira_value": money_string(naira_needed, 2),
            "rate": pick_f64(&quote_value, &["rate"]).unwrap_or(0.0),
        }
    });
    remember(&state, user.id, "crypto.send", &idem, &request_hash, &result).await?;
    Ok(Json(result))
}

fn from_str_f64(value: &str) -> f64 {
    value.parse().unwrap_or(0.0)
}

fn short_address(address: &str) -> String {
    if address.len() <= 14 {
        return address.to_string();
    }
    format!("{}…{}", &address[..8], &address[address.len() - 6..])
}

// ─── Virtual accounts ───────────────────────────────────────────────────────

pub async fn list_virtual_accounts(
    State(state): State<AppState>,
    auth: Auth,
) -> AppResult<Json<Value>> {
    let accounts: Vec<VirtualAccountRow> = sqlx::query_as(
        "SELECT id, account_reference, account_number, account_name, bank_name, bank_code,
                currency, status, created_at
         FROM virtual_accounts WHERE user_id = $1 ORDER BY created_at ASC",
    )
    .bind(auth.user_id)
    .fetch_all(&state.db)
    .await?;
    let mut items: Vec<VirtualAccountDto> = accounts.iter().map(VirtualAccountDto::from).collect();
    items.sort_by_key(|a| a.sort);
    Ok(Json(json!({ "virtual_accounts": items })))
}

#[derive(Debug, Deserialize)]
pub struct CreateVirtualAccountRequest {
    #[serde(default)]
    pub currency: Option<String>,
    #[serde(default)]
    pub account_name: Option<String>,
    #[serde(default)]
    pub account_holder_reference: Option<String>,
}

pub async fn create_virtual_account(
    State(state): State<AppState>,
    auth: Auth,
    headers: HeaderMap,
    Json(req): Json<CreateVirtualAccountRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    user.require_kyc()?;

    let currency = req.currency.unwrap_or_else(|| "NGN".into()).to_ascii_uppercase();
    if currency != "NGN" && currency != "USD" {
        return Err(AppError::validation("currency", "Choose NGN or USD."));
    }

    let existing: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM virtual_accounts WHERE user_id = $1 AND currency = $2 LIMIT 1",
    )
    .bind(user.id)
    .bind(&currency)
    .fetch_optional(&state.db)
    .await?;
    if existing.is_some() {
        return Err(AppError::Conflict(format!(
            "You already have a {currency} virtual account."
        )));
    }

    // KovaPay opens a naira (and USD) account only for a verified BVN, even when
    // the customer verified their identity with a NIN. Ask the profile screen to
    // collect it once, then reuse the sealed number here.
    let sealed_bvn: Option<(Option<Vec<u8>>,)> =
        sqlx::query_as("SELECT kyc_bvn_ciphertext FROM users WHERE id = $1")
            .bind(user.id)
            .fetch_optional(&state.db)
            .await?;
    let bvn = sealed_bvn
        .and_then(|(sealed,)| sealed)
        .map(|sealed| security::open(&sealed, &state.cfg.encryption_key))
        .transpose()?;
    let Some(bvn) = bvn else {
        return Err(AppError::forbidden(
            "bvn_required",
            "Add your BVN in Profile → Identity verification to open this account.",
        ));
    };

    let account_name = req
        .account_name
        .or_else(|| user.kyc_full_name.clone())
        .unwrap_or_else(|| user.full_name.clone());
    let mut payload = json!({
        "currency": currency,
        "account_name": account_name,
        "bvn": bvn,
        "verification_consent": true,
    });
    if let Some(reference) = user.kyc_reference.clone() {
        payload["identity_reference"] = json!(reference);
    }
    if currency == "USD" {
        // The provider validates this field as the string "true"; a JSON
        // boolean is rejected with "permanent must be set to true". It also
        // fails with that same message when `account_holder_reference` is sent,
        // so the account is opened from the BVN alone.
        payload["permanent"] = json!("true");
    }

    let key = user.api_key(&state)?;
    let response = state
        .kova
        .create_virtual_account(&key, payload)
        .await
        .map_err(|e| match e {
            KovaError::Rejected { status, message, .. } if status < 500 => AppError::unprocessable(message),
            other => AppError::Upstream(other.message()),
        })?;

    let account = unwrap_envelope(&response, &["virtual_account"]);
    let account_number = pick_str(account, &["account_number", "number"])
        .ok_or_else(|| AppError::Upstream("Provider did not return an account number.".into()))?;
    let kova_ulid = pick_str(account, &["ulid", "id"])
        .unwrap_or_else(|| format!("local_{}", Uuid::new_v4()));

    sqlx::query(
        "INSERT INTO virtual_accounts (id, user_id, kova_ulid, account_reference, account_number,
                                       account_name, bank_name, bank_code, currency, status)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         ON CONFLICT (user_id, kova_ulid) DO NOTHING",
    )
    .bind(Uuid::new_v4())
    .bind(user.id)
    .bind(&kova_ulid)
    .bind(pick_str(account, &["account_reference"]))
    .bind(&account_number)
    .bind(pick_str(account, &["account_name"]).unwrap_or_else(|| user.full_name.clone()))
    .bind(pick_str(account, &["bank_name", "bank"]).unwrap_or_else(|| "Korapay Virtual Bank".into()))
    .bind(pick_str(account, &["bank_code"]))
    .bind(&currency)
    .bind(pick_str(account, &["status"]).unwrap_or_else(|| "active".into()))
    .execute(&state.db)
    .await?;

    audit(
        &state,
        Some(user.id),
        "virtual_account.created",
        &headers,
        json!({ "currency": currency }),
    )
    .await;

    crate::api::notifications::notify_user(
        &state,
        user.id,
        "account",
        &format!("{currency} account ready"),
        &format!("Your {currency} account {account_number} is ready to receive money."),
        json!({ "currency": currency, "account_number": account_number }),
    )
    .await;

    Ok(Json(json!({
        "virtual_account": {
            "account_number": account_number,
            "account_name": pick_str(account, &["account_name"]).unwrap_or_else(|| user.full_name.clone()),
            "bank_name": pick_str(account, &["bank_name"]).unwrap_or_else(|| "Korapay Virtual Bank".into()),
            "currency": currency,
            "status": pick_str(account, &["status"]).unwrap_or_else(|| "active".into()),
        }
    })))
}

// ─── Banks & withdrawals ────────────────────────────────────────────────────

#[derive(Debug, Serialize)]
pub struct Bank {
    pub name: String,
    pub code: String,
}

pub async fn banks(State(state): State<AppState>, auth: Auth) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    let key = user.api_key(&state)?;

    // The provider only accepts bank codes from its own directory, so its list
    // is the single source of truth. Mixing in the bundled NIP snapshot mixed
    // codes for the same bank (for example OPay 999992 vs the provider's own
    // codes) and payouts failed with "Invalid bank provided".
    let mut items: Vec<Bank> = Vec::new();
    let mut provider_ok = false;
    match state.kova.banks(&key).await {
        Ok(payload) => {
            for item in as_array(&payload, &["banks"]).iter() {
                if let (Some(name), Some(code)) = (
                    pick_str(item, &["name", "bank_name"]),
                    pick_str(item, &["code", "bank_code"]),
                ) {
                    let name = name.trim().to_string();
                    let code = code.trim().to_string();
                    if !name.is_empty() && !code.is_empty() {
                        items.push(Bank { name, code });
                    }
                }
            }
            provider_ok = !items.is_empty();
        }
        Err(e) => tracing::warn!(error = %e.message(), "bank list unavailable, using bundled list"),
    }

    // Only fall back when the provider list is unusable: the bundled codes are
    // not guaranteed to resolve for payouts.
    if !provider_ok {
        for (name, code) in crate::banks::all() {
            items.push(Bank { name, code });
        }
    }
    items.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    items.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    let mut seen_codes = std::collections::HashSet::new();
    items.retain(|bank| seen_codes.insert(bank.code.clone()));

    Ok(Json(json!({ "banks": items, "provider_list": provider_ok })))
}

#[derive(Debug, Deserialize)]
pub struct ResolveBankRequest {
    pub account_number: String,
    pub bank_code: String,
}

pub async fn resolve_bank(
    State(state): State<AppState>,
    auth: Auth,
    Json(req): Json<ResolveBankRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    user.require_kyc()?;
    let number: String = req.account_number.chars().filter(|c| c.is_ascii_digit()).collect();
    if number.len() != 10 {
        return Err(AppError::validation("account_number", "Enter a 10-digit account number."));
    }
    let key = user.api_key(&state)?;
    let payload = state
        .kova
        .validate_bank(&key, &number, req.bank_code.trim())
        .await
        .map_err(|e| match e {
            KovaError::Rejected { status, message, .. } if status < 500 => AppError::unprocessable(message),
            other => AppError::Upstream(other.message()),
        })?;
    Ok(Json(json!({
        "account_number": number,
        "account_name": pick_str(&payload, &["account_name"]).unwrap_or_default(),
        "bank_code": req.bank_code,
    })))
}

#[derive(Debug, Deserialize)]
pub struct FeeRequest {
    pub amount: String,
}

pub async fn withdrawal_fee(
    State(state): State<AppState>,
    auth: Auth,
    Json(req): Json<FeeRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    let amount = parse_amount(&req.amount, "amount")?;
    let key = user.api_key(&state)?;
    let payload = state
        .kova
        .withdrawal_fee(&key, &amount.to_string())
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;
    let (_, available) = ledger_snapshot(&state, &user).await?;

    let fee = pick_f64(&payload, &["fee"]).unwrap_or(0.0);
    let total = pick_f64(&payload, &["total", "total_debit"]).unwrap_or_else(|| amount_to_f64(&amount) + fee);

    Ok(Json(json!({
        "amount": money_string(amount_to_f64(&amount), 2),
        "fee": money_string(fee, 2),
        "total": money_string(total, 2),
        "available": available,
        "sufficient": total <= from_str_f64(&available),
        "currency": "NGN",
    })))
}

#[derive(Debug, Deserialize)]
pub struct WithdrawRequest {
    pub amount: String,
    pub bank_code: String,
    pub account_number: String,
    pub account_name: String,
    #[serde(default)]
    pub narration: Option<String>,
}

pub async fn withdraw(
    State(state): State<AppState>,
    auth: Auth,
    approval: Approval,
    headers: HeaderMap,
    Json(req): Json<WithdrawRequest>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    user.require_kyc()?;
    user.require_pin()?;
    state.limits.money.check(format!("withdraw:{}", user.id))?;
    if approval.user_id != user.id {
        return Err(AppError::Unauthorized("Approval does not belong to this session."));
    }

    let amount = parse_amount(&req.amount, "amount")?;
    let number: String = req.account_number.chars().filter(|c| c.is_ascii_digit()).collect();
    if number.len() != 10 {
        return Err(AppError::validation("account_number", "Enter a 10-digit account number."));
    }
    let account_name = req.account_name.trim().to_string();
    if account_name.len() < 3 {
        return Err(AppError::validation("account_name", "Resolve the account name first."));
    }
    if req.bank_code.trim().is_empty() {
        return Err(AppError::validation("bank_code", "Choose a bank."));
    }

    let idem = idempotency_key(&headers)?;
    let request_hash = sha256_hex(&serde_json::to_string(&json!({
        "amount": amount.to_string(),
        "bank_code": req.bank_code,
        "account_number": number,
        "account_name": account_name,
    })).unwrap_or_default());

    if let Some(previous) = replay_or_start(&state, user.id, "withdrawal.create", &idem, &request_hash).await? {
        return Ok(Json(previous));
    }

    let key = user.api_key(&state)?;
    let fee_value = state
        .kova
        .withdrawal_fee(&key, &amount.to_string())
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;
    let total = pick_f64(&fee_value, &["total", "total_debit"])
        .unwrap_or_else(|| amount_to_f64(&amount));
    let (_, available) = ledger_snapshot(&state, &user).await?;
    if total > from_str_f64(&available) {
        return Err(AppError::Conflict(format!(
            "Your available balance (₦{available}) cannot cover ₦{} including the fee.",
            money_string(total, 2)
        )));
    }

    let reference = format!("kp{}", &security::random_token()[..20]);
    let payload = json!({
        "amount": amount_to_f64(&amount),
        "bank_code": req.bank_code,
        "account_number": number,
        "account_name": account_name,
        "narration": req.narration.clone().unwrap_or_else(|| "KovaPay payout".into()),
        "reference": reference,
        "wallet": "settlement",
    });

    let response = state
        .kova
        .create_withdrawal(&key, payload, &idem)
        .await
        .map_err(|e| match e {
            KovaError::Rejected { status, message, .. } if status < 500 => AppError::unprocessable(message),
            other => AppError::Upstream(other.message()),
        })?;

    approval.consume(&state).await?;

    let withdrawal = unwrap_envelope(&response, &["withdrawal"]);
    let reference = pick_str(withdrawal, &["reference"]).unwrap_or(reference);
    let status = pick_str(withdrawal, &["status"]).unwrap_or_else(|| "pending".into());

    record_transaction(
        &state,
        user.id,
        "withdrawal",
        &status,
        &amount.to_string(),
        "NGN",
        None,
        None,
        &reference,
        Some(&format!("{} • {}", account_name, &number[number.len() - 4..])),
        req.narration.as_deref(),
        json!({ "bank_code": req.bank_code, "fee": total - amount_to_f64(&amount) }),
    )
    .await?;

    audit(
        &state,
        Some(user.id),
        "withdrawal.created",
        &headers,
        json!({ "reference": reference, "amount": amount.to_string() }),
    )
    .await;

    crate::api::notifications::notify_user(
        &state,
        user.id,
        "withdrawal",
        "Withdrawal sent",
        &format!(
            "₦{} is on its way to {} · {}.",
            money_string(amount_to_f64(&amount), 2),
            account_name,
            &number[number.len() - 4..]
        ),
        json!({ "reference": reference, "status": status }),
    )
    .await;

    let result = json!({
        "success": true,
        "withdrawal": {
            "reference": reference,
            "status": status,
            "amount": money_string(amount_to_f64(&amount), 2),
            "account_name": account_name,
            "account_number": number,
        }
    });
    remember(&state, user.id, "withdrawal.create", &idem, &request_hash, &result).await?;
    Ok(Json(result))
}

pub async fn withdrawal(
    State(state): State<AppState>,
    auth: Auth,
    Path(reference): Path<String>,
) -> AppResult<Json<Value>> {
    let user = auth.user(&state).await?;
    let key = user.api_key(&state)?;
    let payload = state
        .kova
        .get_withdrawal(&key, &reference)
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;
    let item = unwrap_envelope(&payload, &["withdrawal"]);
    Ok(Json(json!({
        "reference": pick_str(item, &["reference"]).unwrap_or(reference),
        "status": pick_str(item, &["status"]).unwrap_or_else(|| "pending".into()),
        "amount": pick_str(item, &["amount"]).unwrap_or_else(|| "0".into()),
        "account_name": pick_str(item, &["account_name"]),
        "account_number": pick_str(item, &["account_number"]),
    })))
}

// ─── Sandbox ────────────────────────────────────────────────────────────────

#[derive(Debug, Deserialize)]
pub struct SandboxFundRequest {
    pub account_number: String,
    pub amount: String,
}

/// Development helper: simulates a bank transfer into a virtual account so the
/// deposit → naira ledger path can be exercised without real rails.
pub async fn sandbox_fund(
    State(state): State<AppState>,
    auth: Auth,
    Json(req): Json<SandboxFundRequest>,
) -> AppResult<Json<Value>> {
    if state.cfg.kova_env != crate::config::KovaEnv::Sandbox && !state.cfg.kova_mock {
        return Err(AppError::NotFound("Not available."));
    }
    let user = auth.user(&state).await?;
    let amount = parse_amount(&req.amount, "amount")?;
    let owned: Option<(String,)> = sqlx::query_as(
        "SELECT id FROM virtual_accounts WHERE user_id = $1 AND account_number = $2",
    )
    .bind(user.id)
    .bind(&req.account_number)
    .fetch_optional(&state.db)
    .await?;
    if owned.is_none() {
        return Err(AppError::NotFound("Virtual account not found."));
    }

    let key = user.api_key(&state)?;
    let response = state
        .kova
        .sandbox_fund(&key, json!({
            "account_number": req.account_number,
            "amount": amount_to_f64(&amount),
            "sender_name": user.full_name,
            "sender_bank_name": "GTBank",
        }))
        .await
        .map_err(|e| AppError::Upstream(e.message()))?;

    let _ = record_transaction(
        &state,
        user.id,
        "deposit",
        "completed",
        &amount.to_string(),
        "NGN",
        None,
        None,
        &format!("dep_{}", &Uuid::new_v4().to_string()[..8]),
        Some("Bank transfer"),
        Some("Simulated deposit"),
        json!({ "sandbox": true }),
    )
    .await;

    Ok(Json(json!({ "success": true, "provider": response })))
}

#[allow(dead_code)]
fn hashmap_placeholder() -> HashMap<String, String> {
    HashMap::new()
}

#[allow(dead_code)]
fn time_placeholder() -> DateTime<Utc> {
    Utc::now()
}
