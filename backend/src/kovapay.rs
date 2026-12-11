use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use reqwest::{Client, Method};
use serde_json::{json, Value};

use crate::config::{Config, KovaEnv};

#[derive(Debug, thiserror::Error)]
pub enum KovaError {
    #[error("KovaPay rejected the request ({status}): {message}")]
    Rejected { status: u16, code: Option<String>, message: String },
    #[error("KovaPay is unreachable: {0}")]
    Transport(String),
}

impl KovaError {
    pub fn message(&self) -> String {
        match self {
            KovaError::Rejected { message, .. } => message.clone(),
            KovaError::Transport(_) => {
                "We could not reach the payment network. Please try again.".to_string()
            }
        }
    }

    pub fn is_unauthorized(&self) -> bool {
        matches!(self, KovaError::Rejected { status: 401 | 403, .. })
    }

    pub fn is_duplicate(&self) -> bool {
        matches!(self, KovaError::Rejected { status: 409, .. })
    }
}

/// Thin, uniform wrapper over the documented KovaPay REST surface.
/// Every method returns raw JSON; `normalize.rs` turns it into app DTOs.
#[derive(Clone)]
pub struct KovaPay {
    http: Client,
    base: &'static str,
    env: &'static str,
    mock: bool,
    sim: Arc<Mutex<Sim>>,
}

impl KovaPay {
    pub fn new(config: &Config) -> Self {
        let http = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .connect_timeout(std::time::Duration::from_secs(10))
            .user_agent("KovaPay-Mobile/1.0 (+https://kovapay.online)")
            .build()
            .unwrap_or_default();
        Self {
            http,
            base: config.kova_env.base_url(),
            env: match config.kova_env {
                KovaEnv::Sandbox => "test",
                KovaEnv::Live => "live",
            },
            mock: config.kova_mock,
            sim: Arc::new(Mutex::new(Sim::default())),
        }
    }

    pub fn env(&self) -> &'static str {
        self.env
    }

    pub fn is_mock(&self) -> bool {
        self.mock
    }

    async fn call(
        &self,
        method: Method,
        path: &str,
        key: Option<&str>,
        body: Option<Value>,
        idempotency_key: Option<&str>,
    ) -> Result<Value, KovaError> {
        if self.mock {
            return Ok(self.simulate(method.as_str(), path, body));
        }

        let url = format!("{}{}", self.base, path);
        let mut request = self.http.request(method, &url).header("Accept", "application/json");
        if let Some(key) = key {
            request = request.header("X-KovaPay-Key", key);
        }
        if let Some(idem) = idempotency_key {
            request = request.header("Idempotency-Key", idem);
        }
        if let Some(body) = body {
            request = request.json(&body);
        }

        let response = request
            .send()
            .await
            .map_err(|e| KovaError::Transport(e.to_string()))?;
        let status = response.status();
        let text = response.text().await.unwrap_or_default();
        let value: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({ "raw": text }));

        if !status.is_success() {
            let message = value
                .get("message")
                .and_then(Value::as_str)
                .or_else(|| value.pointer("/error/message").and_then(Value::as_str))
                .map(str::to_string)
                .unwrap_or_else(|| "The payment network rejected this request.".into());
            let code = value
                .get("code")
                .or_else(|| value.pointer("/error/code"))
                .and_then(Value::as_str)
                .map(str::to_string);
            return Err(KovaError::Rejected { status: status.as_u16(), code, message });
        }

        Ok(value)
    }

    // ── Accounts ────────────────────────────────────────────────────────────
    pub async fn signup(
        &self,
        name: &str,
        email: &str,
        password: &str,
        phone: &Option<String>,
    ) -> Result<Value, KovaError> {
        self.call(
            Method::POST,
            "/v1/auth/signup",
            None,
            Some(json!({
                "name": name,
                "email": email,
                "password": password,
                "phone_number": phone,
            })),
            None,
        )
        .await
    }

    pub async fn create_api_key(&self, email: &str, password: &str) -> Result<Value, KovaError> {
        self.call(
            Method::POST,
            "/v1/auth/api-key",
            None,
            Some(json!({ "email": email, "password": password, "environment": self.env })),
            None,
        )
        .await
    }

    pub async fn delete_user(&self, key: &str) -> Result<Value, KovaError> {
        self.call(Method::DELETE, "/v1/user", Some(key), None, None).await
    }

    // ── Wallets ─────────────────────────────────────────────────────────────
    pub async fn list_wallets(&self, key: &str) -> Result<Value, KovaError> {
        self.call(Method::GET, "/v1/wallets", Some(key), None, None).await
    }

    pub async fn create_wallet(&self, key: &str, body: Value) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/wallets", Some(key), Some(body), None).await
    }

    pub async fn delete_wallet(&self, key: &str, wallet: &str) -> Result<Value, KovaError> {
        self.call(Method::DELETE, &format!("/v1/wallets/{wallet}"), Some(key), None, None)
            .await
    }

    pub async fn wallet_balance(
        &self,
        key: &str,
        wallet: &str,
        token: Option<&str>,
    ) -> Result<Value, KovaError> {
        let path = match token {
            Some(token) => format!("/v1/wallets/{wallet}/balance?token={token}"),
            None => format!("/v1/wallets/{wallet}/balance"),
        };
        self.call(Method::GET, &path, Some(key), None, None).await
    }

    // ── Ledger ──────────────────────────────────────────────────────────────
    pub async fn ledger_balance(&self, key: &str, currency: &str) -> Result<Value, KovaError> {
        self.call(
            Method::GET,
            &format!("/v1/ledger/balance?currency={currency}"),
            Some(key),
            None,
            None,
        )
        .await
    }

    pub async fn ledger_entries(&self, key: &str, page: u32) -> Result<Value, KovaError> {
        self.call(
            Method::GET,
            &format!("/v1/ledger/entries?page={page}"),
            Some(key),
            None,
            None,
        )
        .await
    }

    pub async fn transactions(&self, key: &str, limit: u32, offset: u32) -> Result<Value, KovaError> {
        self.call(
            Method::GET,
            &format!("/v1/transactions?limit={limit}&offset={offset}"),
            Some(key),
            None,
            None,
        )
        .await
    }

    // ── Crypto ──────────────────────────────────────────────────────────────
    pub async fn rates(&self, key: &str, from: &str, to: &str) -> Result<Value, KovaError> {
        self.call(
            Method::GET,
            &format!("/v1/crypto/rates?from_currency={from}&to_currency={to}"),
            Some(key),
            None,
            None,
        )
        .await
    }

    pub async fn estimate(
        &self,
        key: &str,
        from: &str,
        to: &str,
        amount: &str,
    ) -> Result<Value, KovaError> {
        self.call(
            Method::GET,
            &format!("/v1/crypto/convert/estimate?from_currency={from}&to_currency={to}&amount={amount}"),
            Some(key),
            None,
            None,
        )
        .await
    }

    pub async fn send_crypto(
        &self,
        key: &str,
        body: Value,
        idempotency_key: &str,
    ) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/crypto/send", Some(key), Some(body), Some(idempotency_key))
            .await
    }

    // ── Identity ────────────────────────────────────────────────────────────
    pub async fn verify_identity(&self, key: &str, body: Value) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/identity/verify", Some(key), Some(body), None).await
    }

    pub async fn list_identities(&self, key: &str) -> Result<Value, KovaError> {
        self.call(Method::GET, "/v1/identity", Some(key), None, None).await
    }

    // ── Virtual accounts ────────────────────────────────────────────────────
    pub async fn create_virtual_account(&self, key: &str, body: Value) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/virtual-accounts/create", Some(key), Some(body), None)
            .await
    }

    pub async fn list_virtual_accounts(&self, key: &str) -> Result<Value, KovaError> {
        self.call(Method::GET, "/v1/virtual-accounts", Some(key), None, None).await
    }

    // ── Banks & withdrawals ─────────────────────────────────────────────────
    pub async fn banks(&self, key: &str) -> Result<Value, KovaError> {
        self.call(Method::GET, "/v1/banks", Some(key), None, None).await
    }

    pub async fn validate_bank(
        &self,
        key: &str,
        account_number: &str,
        bank_code: &str,
    ) -> Result<Value, KovaError> {
        self.call(
            Method::POST,
            "/v1/banks/validate",
            Some(key),
            Some(json!({ "account_number": account_number, "bank_code": bank_code })),
            None,
        )
        .await
    }

    pub async fn withdrawal_fee(&self, key: &str, amount: &str) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/withdrawals/fee", Some(key), Some(json!({ "amount": amount })), None)
            .await
    }

    pub async fn create_withdrawal(
        &self,
        key: &str,
        body: Value,
        idempotency_key: &str,
    ) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/withdrawals", Some(key), Some(body), Some(idempotency_key))
            .await
    }

    pub async fn get_withdrawal(&self, key: &str, reference: &str) -> Result<Value, KovaError> {
        self.call(Method::GET, &format!("/v1/withdrawals/{reference}"), Some(key), None, None)
            .await
    }

    // ── Sandbox ─────────────────────────────────────────────────────────────
    pub async fn sandbox_fund(&self, key: &str, body: Value) -> Result<Value, KovaError> {
        self.call(Method::POST, "/v1/sandbox/fund-virtual-account", Some(key), Some(body), None)
            .await
    }

    // ── Simulator ───────────────────────────────────────────────────────────
    /// Local, stateful stand-in used when `KOVAPAY_MOCK=true`. It implements the
    /// same shapes as the documented API so the app can be exercised end to end
    /// without moving money.
    fn simulate(&self, method: &str, path: &str, body: Option<Value>) -> Value {
        let mut sim = self.sim.lock().expect("simulator poisoned");
        let body = body.unwrap_or(Value::Null);
        sim.seq += 1;
        let seq = sim.seq;
        let key = body
            .get("_key")
            .and_then(Value::as_str)
            .map(str::to_string)
            .unwrap_or_else(|| "kk_test_mock".to_string());
        let route = path.split('?').next().unwrap_or(path);

        match (method, route) {
            ("POST", "/v1/auth/signup") => json!({
                "message": "User created successfully.",
                "user": {
                    "id": seq,
                    "ulid": format!("01MOCKUSER{seq:08}"),
                    "email": body.get("email").cloned().unwrap_or(Value::Null),
                }
            }),
            ("POST", "/v1/auth/api-key") => json!({
                "message": "API key generated successfully.",
                "api_key": {
                    "id": seq,
                    "key_id": format!("01MOCKKEY{seq:08}"),
                    "name": "Mobile",
                    "environment": self.env,
                    "scopes": ["wallets:read", "crypto:send"],
                },
                "raw_key": format!("kk_test_mock_{seq:012}"),
            }),
            ("DELETE", "/v1/user") => json!({ "success": true, "message": "Account deleted successfully." }),
            ("GET", "/v1/wallets") => json!({ "wallets": sim.wallets.get(key.as_str()).cloned().unwrap_or_default() }),
            ("POST", "/v1/wallets") => {
                let network = body.get("network").and_then(Value::as_str).unwrap_or("ethereum");
                let asset = body.get("asset").and_then(Value::as_str).map(str::to_string);
                let address = mock_address(network, seq);
                let entry = json!({
                    "ulid": format!("01MOCKWALLET{seq:06}"),
                    "network": network,
                    "asset": asset,
                    "token_standard": body.get("token_standard").cloned().unwrap_or(Value::Null),
                    "address": address,
                    "label": body.get("label").cloned().unwrap_or(Value::Null),
                    "auto_convert": body.get("auto_convert").cloned().unwrap_or(json!(false)),
                    "wallet_type": "deposit",
                    "status": "active",
                    "created_at": chrono::Utc::now().to_rfc3339(),
                });
                sim.wallets.entry(key.clone()).or_default().push(entry.clone());
                json!({ "message": "Wallet created successfully.", "wallet": entry })
            }
            ("DELETE", p) if p.starts_with("/v1/wallets/") => {
                let id = p.trim_start_matches("/v1/wallets/");
                if let Some(list) = sim.wallets.get_mut(key.as_str()) {
                    list.retain(|w| w.get("ulid").and_then(Value::as_str) != Some(id));
                }
                json!({ "success": true, "message": "Wallet deleted." })
            }
            ("GET", p) if p.ends_with("/balance") => json!({
                "balance": "0",
                "available": "0",
                "asset": body.get("token").cloned().unwrap_or(Value::Null),
            }),
            ("GET", "/v1/ledger/balance") => {
                let balance = sim.ledger.get(key.as_str()).copied().unwrap_or(0.0);
                json!({
                    "balance": format!("{balance:.2}"),
                    "available": format!("{balance:.2}"),
                    "currency": "NGN",
                })
            }
            ("GET", "/v1/ledger/entries") => {
                let entries: Vec<Value> = sim
                    .txns
                    .get(key.as_str())
                    .map(|t| t.iter().take(20).cloned().collect())
                    .unwrap_or_default();
                json!({ "entries": entries, "current_page": 1, "last_page": 1 })
            }
            ("GET", "/v1/transactions") => {
                let items = sim.txns.get(key.as_str()).cloned().unwrap_or_default();
                json!({ "transactions": items, "total": items.len() })
            }
            ("POST", "/v1/crypto/send") => {
                let amount = body.get("amount").and_then(Value::as_f64).unwrap_or(0.0);
                let symbol = body.get("token").and_then(Value::as_str).unwrap_or("USDT");
                let naira = amount * mock_price(symbol);
                let balance = sim.ledger.get(key.as_str()).copied().unwrap_or(0.0);
                if balance < naira {
                    return json!({
                        "message": "Insufficient balance to cover this transfer.",
                        "code": "insufficient_balance",
                    });
                }
                sim.ledger.insert(key.clone(), balance - naira);
                let reference = format!("kf_tx_{seq:08}");
                let record = json!({
                    "reference": reference,
                    "status": "processing",
                    "amount": format!("{amount:.8}"),
                    "asset": symbol,
                    "network": body.get("network").cloned().unwrap_or(Value::Null),
                    "destination_address": body.get("destination_address").cloned().unwrap_or(Value::Null),
                    "transaction_hash": format!("0xmock{seq:056}"),
                    "created_at": chrono::Utc::now().to_rfc3339(),
                });
                sim.txns.entry(key.clone()).or_default().push(record.clone());
                json!({ "message": "Transfer queued.", "transaction": record })
            }
            ("GET", "/v1/crypto/rates") => {
                let from = query_param(path, "from_currency").unwrap_or_else(|| "USDT".into());
                let to = query_param(path, "to_currency").unwrap_or_else(|| "NGN".into());
                let rate = if to == "NGN" { mock_price(&from) } else { 1.0 };
                json!({ "from_currency": from, "to_currency": to, "rate": format!("{rate:.2}") })
            }
            ("GET", "/v1/crypto/convert/estimate") => {
                let from = query_param(path, "from_currency").unwrap_or_else(|| "USDT".into());
                let amount: f64 = query_param(path, "amount")
                    .and_then(|a| a.parse().ok())
                    .unwrap_or(0.0);
                let rate = mock_price(&from);
                json!({
                    "from_currency": from,
                    "to_currency": "NGN",
                    "amount": format!("{amount:.8}"),
                    "rate": format!("{rate:.2}"),
                    "converted_amount": format!("{:.2}", amount * rate),
                    "fee": format!("{:.2}", amount * rate * 0.005),
                })
            }
            ("POST", "/v1/identity/verify") => {
                let id_type = body.get("id_type").and_then(Value::as_str).unwrap_or("bvn");
                let number = body.get("id_number").and_then(Value::as_str).unwrap_or("00000000000");
                let masked = format!("*******{}", &number[number.len().saturating_sub(4)..]);
                let first = body.get("first_name").and_then(Value::as_str).unwrap_or("Kova");
                let last = body.get("last_name").and_then(Value::as_str).unwrap_or("Customer");
                json!({
                    "success": true,
                    "message": "Identity verified successfully.",
                    "identity": {
                        "reference": format!("VR-MOCK{seq:06}"),
                        "id_type": id_type,
                        "id_number_masked": masked,
                        "status": "verified",
                        "first_name": first,
                        "last_name": last,
                        "full_name": format!("{first} {last}"),
                    }
                })
            }
            ("GET", "/v1/identity") => json!({ "identities": [] }),
            ("POST", "/v1/virtual-accounts/create") => {
                let currency = body
                    .get("currency")
                    .and_then(Value::as_str)
                    .unwrap_or("NGN")
                    .to_uppercase();
                let number = format!("{:010}", 10_0000_0000u64 + seq * 7919 % 8_999_999_999);
                let account = json!({
                    "ulid": format!("01MOCKVA{seq:08}"),
                    "account_reference": format!("kpy_mock{seq:06}"),
                    "account_number": number,
                    "account_name": body.get("account_name").cloned().unwrap_or(json!("Kova Customer")),
                    "bank_name": if currency == "USD" { "Korapay USD Virtual Bank" } else { "Korapay Virtual Bank" },
                    "bank_code": if currency == "USD" { "100" } else { "000" },
                    "currency": currency,
                    "status": "active",
                });
                sim.accounts.entry(key.clone()).or_default().push(account.clone());
                json!({ "message": "Virtual account created successfully.", "virtual_account": account })
            }
            ("GET", "/v1/virtual-accounts") => json!({
                "virtual_accounts": sim.accounts.get(key.as_str()).cloned().unwrap_or_default()
            }),
            ("GET", "/v1/banks") => json!({
                "banks": crate::banks::BANKS
                    .iter()
                    .map(|b| json!({ "name": b.name, "code": b.code }))
                    .collect::<Vec<_>>()
            }),
            ("POST", "/v1/banks/validate") => {
                // A mock cannot know the real holder, but the name should still look
                // like a resolved NUBAN account rather than a fixed placeholder.
                let digits: String = body
                    .get("account_number")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .chars()
                    .filter(char::is_ascii_digit)
                    .collect();
                if digits.len() != 10 {
                    return json!({ "message": "Enter a 10-digit account number.", "code": "invalid_account" });
                }
                json!({
                    "account_number": digits,
                    "account_name": "KOVA CUSTOMER",
                    "bank_code": body.get("bank_code").cloned().unwrap_or(Value::Null),
                })
            }
            ("POST", "/v1/withdrawals/fee") => {
                let amount = body.get("amount").and_then(Value::as_f64).unwrap_or(0.0);
                let fee = if amount >= 50_000.0 { 50.0 } else { 25.0 };
                json!({
                    "amount": format!("{amount:.2}"),
                    "fee": format!("{fee:.2}"),
                    "total": format!("{:.2}", amount + fee),
                    "currency": "NGN",
                })
            }
            ("POST", "/v1/withdrawals") => {
                let amount = body.get("amount").and_then(Value::as_f64).unwrap_or(0.0);
                let balance = sim.ledger.get(key.as_str()).copied().unwrap_or(0.0);
                if balance < amount {
                    return json!({ "message": "Insufficient ledger balance.", "code": "insufficient_balance" });
                }
                sim.ledger.insert(key.clone(), balance - amount);
                let reference = body
                    .get("reference")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("wd_mock_{seq:06}"));
                let record = json!({
                    "reference": reference,
                    "status": "processing",
                    "amount": format!("{amount:.2}"),
                    "currency": "NGN",
                    "account_number": body.get("account_number").cloned().unwrap_or(Value::Null),
                    "account_name": body.get("account_name").cloned().unwrap_or(Value::Null),
                    "bank_code": body.get("bank_code").cloned().unwrap_or(Value::Null),
                    "created_at": chrono::Utc::now().to_rfc3339(),
                });
                sim.withdrawals.insert(reference, record.clone());
                json!({ "message": "Withdrawal queued.", "withdrawal": record })
            }
            ("GET", p) if p.starts_with("/v1/withdrawals/") => {
                let reference = p.trim_start_matches("/v1/withdrawals/");
                sim.withdrawals
                    .get(reference)
                    .cloned()
                    .unwrap_or_else(|| json!({ "message": "Withdrawal not found." }))
            }
            ("POST", "/v1/sandbox/fund-virtual-account") => {
                let number = body.get("account_number").and_then(Value::as_str).unwrap_or_default();
                let amount = body.get("amount").and_then(Value::as_f64).unwrap_or(0.0);
                let owner = sim
                    .accounts
                    .iter()
                    .find(|(_, accounts)| {
                        accounts.iter().any(|a| {
                            a.get("account_number").and_then(Value::as_str) == Some(number)
                        })
                    })
                    .map(|(k, _)| k.clone())
                    .unwrap_or(key.clone());
                *sim.ledger.entry(owner.clone()).or_insert(0.0) += amount;
                sim.txns.entry(owner).or_default().push(json!({
                    "reference": format!("dep_mock_{seq:06}"),
                    "type": "deposit",
                    "status": "completed",
                    "amount": format!("{amount:.2}"),
                    "currency": "NGN",
                    "description": "Bank transfer deposit",
                    "created_at": chrono::Utc::now().to_rfc3339(),
                }));
                json!({
                    "account_number": number,
                    "amount": amount,
                    "sender_name": body.get("sender_name").cloned().unwrap_or(json!("Test Sender")),
                    "sender_bank_name": body.get("sender_bank_name").cloned().unwrap_or(json!("GTBank")),
                })
            }
            _ => json!({ "message": format!("Simulator has no route for {method} {route}") }),
        }
    }
}

fn query_param(path: &str, name: &str) -> Option<String> {
    let query = path.split_once('?')?.1;
    for pair in query.split('&') {
        let (k, v) = pair.split_once('=')?;
        if k == name {
            return Some(v.to_string());
        }
    }
    None
}

fn mock_price(symbol: &str) -> f64 {
    match symbol.to_ascii_uppercase().as_str() {
        "BTC" => 152_400_000.0,
        "ETH" => 5_180_000.0,
        "BNB" => 904_000.0,
        "SOL" => 318_000.0,
        "TRX" => 262.0,
        "POL" | "MATIC" => 812.0,
        "USDC" | "USDT" | "DAI" | "USD" => 1_560.0,
        _ => 1_560.0,
    }
}

fn mock_address(network: &str, seq: u64) -> String {
    let hex_seed: String = (0..40).map(|i| format!("{:x}", (seq * 31 + i) % 16)).collect();
    match network {
        "ethereum" | "bsc" | "polygon" | "arbitrum" | "optimism" | "base" | "avalanche"
        | "fantom" | "cronos" | "linea" | "scroll" | "zksync" | "celo" | "mantle" => {
            format!("0x{hex_seed}")
        }
        "tron" => format!("T{}", &hex_seed[..33].to_uppercase()),
        "solana" => format!("{}{}{}", &hex_seed[..12], &hex_seed[12..24], &hex_seed[24..40]),
        "bitcoin" => format!("bc1q{}", &hex_seed[..32]),
        "litecoin" => format!("ltc1q{}", &hex_seed[..32]),
        "dogecoin" => format!("D{}", &hex_seed[..33]),
        "xrp" => format!("r{}", &hex_seed[..33]),
        "stellar" => format!("G{}", &hex_seed[..55].to_uppercase()),
        _ => format!("kv{hex_seed}"),
    }
}

#[derive(Default)]
struct Sim {
    seq: u64,
    wallets: HashMap<String, Vec<Value>>,
    ledger: HashMap<String, f64>,
    accounts: HashMap<String, Vec<Value>>,
    txns: HashMap<String, Vec<Value>>,
    withdrawals: HashMap<String, Value>,
}
