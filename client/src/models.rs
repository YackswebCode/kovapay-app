use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub full_name: String,
    #[serde(default)]
    pub phone_number: Option<String>,
    #[serde(default)]
    pub email_verified: bool,
    #[serde(default)]
    pub pin_set: bool,
    #[serde(default)]
    pub kyc_status: String,
    #[serde(default)]
    pub kyc_full_name: Option<String>,
    #[serde(default)]
    pub kyc_id_type: Option<String>,
    #[serde(default)]
    pub kyc_id_masked: Option<String>,
    #[serde(default)]
    pub account_status: String,
    #[serde(default)]
    pub environment: String,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub last_login_at: Option<String>,
}

impl Profile {
    pub fn is_kyc_verified(&self) -> bool {
        self.kyc_status == "verified"
    }

    pub fn first_name(&self) -> String {
        self.full_name
            .split_whitespace()
            .next()
            .unwrap_or("there")
            .to_string()
    }

    pub fn initials(&self) -> String {
        let mut chars = self
            .full_name
            .split_whitespace()
            .filter_map(|part| part.chars().next())
            .take(2);
        let first = chars.next().unwrap_or('K');
        let second = chars.next();
        match second {
            Some(second) => format!("{first}{second}").to_uppercase(),
            None => first.to_uppercase().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TokenBundle {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub profile: Profile,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct RegisterResponse {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub expires_in: i64,
    #[serde(default)]
    pub requires_email_verification: bool,
    #[serde(default)]
    pub debug_code: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct OtpIssued {
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub expires_in: i64,
    #[serde(default)]
    pub debug_code: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Approval {
    #[serde(default)]
    pub transaction_token: String,
    #[serde(default)]
    pub expires_in: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Wallet {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub network: String,
    #[serde(default)]
    pub network_name: String,
    #[serde(default)]
    pub asset_symbol: String,
    #[serde(default)]
    pub asset_name: String,
    #[serde(default)]
    pub token_standard: Option<String>,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub auto_convert: bool,
}

impl Wallet {
    pub fn subtitle(&self) -> String {
        match &self.token_standard {
            Some(std) => format!("{} · {}", self.network_name, std),
            None => self.network_name.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct VirtualAccount {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub account_reference: Option<String>,
    #[serde(default)]
    pub account_number: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub bank_name: String,
    #[serde(default)]
    pub bank_code: Option<String>,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created_at: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Transaction {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub amount: String,
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub asset: Option<String>,
    #[serde(default)]
    pub network: Option<String>,
    #[serde(default)]
    pub reference: String,
    #[serde(default)]
    pub counterparty: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub occurred_at: Option<String>,
}

impl Transaction {
    pub fn is_credit(&self) -> bool {
        matches!(self.kind.as_str(), "deposit" | "crypto_receive" | "conversion")
    }

    pub fn title(&self) -> String {
        match self.kind.as_str() {
            "deposit" => self
                .description
                .clone()
                .unwrap_or_else(|| "Money received".into()),
            "withdrawal" => "Bank withdrawal".into(),
            "crypto_send" => {
                let asset = self.asset.clone().unwrap_or_else(|| "Crypto".into());
                format!("Sent {asset}")
            }
            "crypto_receive" => {
                let asset = self.asset.clone().unwrap_or_else(|| "Crypto".into());
                format!("Received {asset}")
            }
            "conversion" => "Crypto converted".into(),
            other => {
                let mut chars = other.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => "Transaction".into(),
                }
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TransactionPage {
    #[serde(default)]
    pub items: Vec<Transaction>,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LedgerView {
    #[serde(default)]
    pub currency: String,
    #[serde(default)]
    pub balance: String,
    #[serde(default)]
    pub available: String,
    #[serde(default)]
    pub entries: Vec<Transaction>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Dashboard {
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub kyc_required: bool,
    #[serde(default)]
    pub ledger: LedgerView,
    #[serde(default)]
    pub wallets: Vec<Wallet>,
    #[serde(default)]
    pub virtual_accounts: Vec<VirtualAccount>,
    #[serde(default)]
    pub recent: Vec<Transaction>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Quote {
    #[serde(default)]
    pub from_asset: String,
    #[serde(default)]
    pub to_currency: String,
    #[serde(default)]
    pub rate: String,
    #[serde(default)]
    pub amount: String,
    #[serde(default)]
    pub naira_value: String,
    #[serde(default)]
    pub fee: String,
    #[serde(default)]
    pub total_naira: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Network {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub native_symbol: String,
    #[serde(default)]
    pub native_name: String,
    #[serde(default)]
    pub address_hint: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CatalogAsset {
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub token_standard: String,
    #[serde(default)]
    pub network: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Catalog {
    #[serde(default)]
    pub networks: Vec<Network>,
    #[serde(default)]
    pub assets: Vec<CatalogAsset>,
}

impl Catalog {
    pub fn network(&self, id: &str) -> Option<&Network> {
        self.networks.iter().find(|n| n.id == id)
    }

    pub fn assets_for(&self, network: &str) -> Vec<&CatalogAsset> {
        self.assets.iter().filter(|a| a.network == network).collect()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct KycStatus {
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub id_type: Option<String>,
    #[serde(default)]
    pub id_masked: Option<String>,
    #[serde(default)]
    pub reference: Option<String>,
    #[serde(default)]
    pub verified_at: Option<String>,
    #[serde(default)]
    pub bvn_masked: Option<String>,
    #[serde(default)]
    pub bvn_verified_at: Option<String>,
    #[serde(default)]
    pub has_bvn: bool,
    #[serde(default)]
    pub nin_masked: Option<String>,
    #[serde(default)]
    pub nin_verified_at: Option<String>,
    #[serde(default)]
    pub has_nin: bool,
    #[serde(default)]
    pub can_create_ngn_account: bool,
    #[serde(default)]
    pub can_create_usd_account: bool,
    #[serde(default)]
    pub can_send_crypto: bool,
    #[serde(default)]
    pub can_withdraw: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Notification {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub read_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
}

impl Notification {
    pub fn is_unread(&self) -> bool {
        self.read_at.is_none()
    }

    /// Groups the event kind into the filters shown on the notifications page.
    pub fn category(&self) -> &'static str {
        match self.kind.as_str() {
            "deposit" | "crypto_receive" | "withdrawal" | "crypto_send" | "account" | "identity" => {
                "activity"
            }
            "security" => "security",
            _ => "updates",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct NotificationPage {
    #[serde(default)]
    pub items: Vec<Notification>,
    #[serde(default)]
    pub unread: i64,
    #[serde(default)]
    pub has_more: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Bank {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ResolvedAccount {
    #[serde(default)]
    pub account_number: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub bank_code: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WithdrawalFee {
    #[serde(default)]
    pub amount: String,
    #[serde(default)]
    pub fee: String,
    #[serde(default)]
    pub total: String,
    #[serde(default)]
    pub available: String,
    #[serde(default)]
    pub sufficient: bool,
    #[serde(default)]
    pub currency: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SendOutcome {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub transaction: SentTransaction,
    #[serde(default)]
    pub quote: SendQuote,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SentTransaction {
    #[serde(default)]
    pub reference: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub amount: String,
    #[serde(default)]
    pub asset: String,
    #[serde(default)]
    pub network: String,
    #[serde(default)]
    pub destination: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SendQuote {
    #[serde(default)]
    pub naira_value: String,
    #[serde(default)]
    pub rate: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WithdrawalOutcome {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub withdrawal: WithdrawalInfo,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WithdrawalInfo {
    #[serde(default)]
    pub reference: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub amount: String,
    #[serde(default)]
    pub account_name: String,
    #[serde(default)]
    pub account_number: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SessionInfo {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub device_name: Option<String>,
    #[serde(default)]
    pub platform: Option<String>,
    #[serde(default)]
    pub ip_address: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub last_used_at: Option<String>,
    #[serde(default)]
    pub current: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct SecurityOverview {
    #[serde(default)]
    pub profile: Profile,
    #[serde(default)]
    pub sessions: Vec<SessionInfo>,
    #[serde(default)]
    pub pin_locked_until: Option<String>,
    #[serde(default)]
    pub pin_attempts_left: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct CloseAccountResult {
    #[serde(default)]
    pub success: bool,
    #[serde(default)]
    pub message: String,
    #[serde(default)]
    pub warning: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct WalletBalance {
    #[serde(default)]
    pub wallet_id: String,
    #[serde(default)]
    pub asset: String,
    #[serde(default)]
    pub balance: String,
    #[serde(default)]
    pub network: String,
}
