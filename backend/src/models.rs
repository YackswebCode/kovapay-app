use chrono::{DateTime, Utc};
use sqlx::FromRow;
use uuid::Uuid;

use crate::catalog;
use crate::error::{AppError, AppResult};
use crate::security;
use crate::state::AppState;

#[derive(Debug, Clone, FromRow)]
pub struct UserRow {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub phone_number: Option<String>,
    pub password_hash: String,
    pub pin_hash: Option<String>,
    pub pin_updated_at: Option<DateTime<Utc>>,
    pub pin_failed_attempts: i32,
    pub pin_locked_until: Option<DateTime<Utc>>,
    pub email_verified_at: Option<DateTime<Utc>>,
    pub kyc_status: String,
    pub kyc_reference: Option<String>,
    pub kyc_full_name: Option<String>,
    pub kyc_id_type: Option<String>,
    pub kyc_id_masked: Option<String>,
    pub kyc_verified_at: Option<DateTime<Utc>>,
    pub kyc_bvn_masked: Option<String>,
    pub kyc_bvn_verified_at: Option<DateTime<Utc>>,
    pub kyc_nin_masked: Option<String>,
    pub kyc_nin_verified_at: Option<DateTime<Utc>>,
    pub kova_user_ulid: Option<String>,
    pub kova_key_id: Option<String>,
    pub kova_key_ciphertext: Option<Vec<u8>>,
    pub kova_env: String,
    pub kova_provisioned_at: Option<DateTime<Utc>>,
    pub status: String,
    pub last_login_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

impl UserRow {
    pub const COLUMNS: &'static str = "id, email, full_name, phone_number, password_hash, pin_hash, \
        pin_updated_at, pin_failed_attempts, pin_locked_until, email_verified_at, kyc_status, \
        kyc_reference, kyc_full_name, kyc_id_type, kyc_id_masked, kyc_verified_at, \
        kyc_bvn_masked, kyc_bvn_verified_at, kyc_nin_masked, kyc_nin_verified_at, \
        kova_user_ulid, kova_key_id, kova_key_ciphertext, kova_env, kova_provisioned_at, \
        status, last_login_at, created_at";

    pub fn is_verified(&self) -> bool {
        self.email_verified_at.is_some()
    }

    pub fn is_kyc_verified(&self) -> bool {
        self.kyc_status == "verified"
    }

    /// The user's own KovaPay secret, decrypted for a single upstream call.
    pub fn api_key(&self, state: &AppState) -> AppResult<String> {
        let sealed = self
            .kova_key_ciphertext
            .as_ref()
            .ok_or_else(|| AppError::Internal(anyhow::anyhow!("user {} has no KovaPay key", self.id)))?;
        security::open(sealed, &state.cfg.encryption_key)
    }

    /// Money movement is blocked until identity verification succeeds.
    pub fn require_kyc(&self) -> AppResult<()> {
        if self.is_kyc_verified() {
            Ok(())
        } else {
            Err(AppError::forbidden(
                "kyc_required",
                "Verify your identity (BVN or NIN) to use this feature.",
            ))
        }
    }

    pub fn has_bvn(&self) -> bool {
        self.kyc_bvn_masked.is_some()
    }

    pub fn require_pin(&self) -> AppResult<()> {
        if self.pin_hash.is_some() {
            Ok(())
        } else {
            Err(AppError::forbidden("pin_required", "Set your 4-digit transaction PIN first."))
        }
    }
}

#[derive(Debug, serde::Serialize)]
pub struct ProfileDto {
    pub id: Uuid,
    pub email: String,
    pub full_name: String,
    pub phone_number: Option<String>,
    pub email_verified: bool,
    pub pin_set: bool,
    pub kyc_status: String,
    pub kyc_full_name: Option<String>,
    pub kyc_id_type: Option<String>,
    pub kyc_id_masked: Option<String>,
    pub account_status: String,
    pub environment: String,
    pub created_at: DateTime<Utc>,
    pub last_login_at: Option<DateTime<Utc>>,
}

impl ProfileDto {
    pub fn from_user(user: &UserRow) -> Self {
        Self {
            id: user.id,
            email: user.email.clone(),
            full_name: user.full_name.clone(),
            phone_number: user.phone_number.clone(),
            email_verified: user.is_verified(),
            pin_set: user.pin_hash.is_some(),
            kyc_status: user.kyc_status.clone(),
            kyc_full_name: user.kyc_full_name.clone(),
            kyc_id_type: user.kyc_id_type.clone(),
            kyc_id_masked: user.kyc_id_masked.clone(),
            account_status: user.status.clone(),
            environment: user.kova_env.clone(),
            created_at: user.created_at,
            last_login_at: user.last_login_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct WalletRow {
    pub id: Uuid,
    pub kova_wallet_id: String,
    pub network: String,
    pub asset: Option<String>,
    pub token_standard: Option<String>,
    pub label: String,
    pub address: String,
    pub auto_convert: bool,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct WalletDto {
    pub id: Uuid,
    pub network: String,
    pub network_name: String,
    pub asset_symbol: String,
    pub asset_name: String,
    pub token_standard: Option<String>,
    pub label: String,
    pub address: String,
    pub icon: String,
    pub auto_convert: bool,
    pub created_at: DateTime<Utc>,
}

impl From<&WalletRow> for WalletDto {
    fn from(wallet: &WalletRow) -> Self {
        let network = catalog::network(&wallet.network);
        let symbol = catalog::asset_symbol_for(&wallet.network, wallet.asset.as_deref());
        // Look the token up on its network first, then by standard, so a USDT
        // wallet on Ethereum reads "USDT Tether USD", never "ETH Ether".
        let asset = catalog::find_asset(&wallet.network, &symbol, wallet.token_standard.as_deref());
        let is_token = wallet.asset.as_deref().is_some_and(|a| !a.trim().is_empty());
        Self {
            id: wallet.id,
            network: wallet.network.clone(),
            network_name: network.map(|n| n.name.to_string()).unwrap_or_else(|| wallet.network.clone()),
            asset_symbol: symbol.clone(),
            asset_name: asset
                .map(|a| a.name.to_string())
                .or_else(|| if is_token { None } else { network.map(|n| n.native_name.to_string()) })
                .unwrap_or_else(|| symbol.clone()),
            token_standard: wallet.token_standard.clone(),
            label: wallet.label.clone(),
            address: wallet.address.clone(),
            icon: asset
                .map(|a| a.icon.to_string())
                .or_else(|| if is_token { None } else { network.map(|n| n.icon.to_string()) })
                .unwrap_or_else(|| symbol.to_ascii_lowercase()),
            auto_convert: wallet.auto_convert,
            created_at: wallet.created_at,
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct VirtualAccountRow {
    pub id: Uuid,
    pub account_reference: Option<String>,
    pub account_number: String,
    pub account_name: String,
    pub bank_name: String,
    pub bank_code: Option<String>,
    pub currency: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct VirtualAccountDto {
    pub id: Uuid,
    pub account_reference: Option<String>,
    pub account_number: String,
    pub account_name: String,
    pub bank_name: String,
    pub bank_code: Option<String>,
    pub currency: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    /// Sort key so the app always shows NGN before USD.
    pub sort: u8,
}

impl From<&VirtualAccountRow> for VirtualAccountDto {
    fn from(account: &VirtualAccountRow) -> Self {
        Self {
            id: account.id,
            account_reference: account.account_reference.clone(),
            account_number: account.account_number.clone(),
            account_name: account.account_name.clone(),
            bank_name: account.bank_name.clone(),
            bank_code: account.bank_code.clone(),
            currency: account.currency.clone(),
            status: account.status.clone(),
            created_at: account.created_at,
            sort: match account.currency.as_str() {
                "NGN" => 0,
                "USD" => 1,
                _ => 2,
            },
        }
    }
}

#[derive(Debug, Clone, FromRow)]
pub struct TransactionRow {
    pub id: Uuid,
    pub kind: String,
    pub status: String,
    pub amount: sqlx::types::BigDecimal,
    pub currency: String,
    pub asset: Option<String>,
    pub network: Option<String>,
    pub reference: String,
    pub counterparty: Option<String>,
    pub description: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TransactionDto {
    pub id: Uuid,
    pub kind: String,
    pub status: String,
    pub amount: String,
    pub currency: String,
    pub asset: Option<String>,
    pub network: Option<String>,
    pub reference: String,
    pub counterparty: Option<String>,
    pub description: Option<String>,
    pub occurred_at: DateTime<Utc>,
}

impl From<&TransactionRow> for TransactionDto {
    fn from(tx: &TransactionRow) -> Self {
        use std::str::FromStr;
        Self {
            id: tx.id,
            kind: tx.kind.clone(),
            status: tx.status.clone(),
            amount: tx.amount.to_string(),
            currency: tx.currency.clone(),
            asset: tx.asset.clone(),
            network: tx.network.clone(),
            reference: tx.reference.clone(),
            counterparty: tx.counterparty.clone(),
            description: tx.description.clone(),
            occurred_at: tx.occurred_at,
        }
    }
}
