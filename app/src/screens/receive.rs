//! Receiving money: naira (and USD) virtual accounts plus wallet addresses.

use dioxus::prelude::*;
use kovapay_client::format::short_address;

use crate::components::{AppBar, CopyButton, EmptyState, Notice, SectionHead};
use crate::icons::{AssetGlyph, Icon, NetworkGlyph};
use crate::store::{Route, Store, ToastKind};
use crate::screens::home::AccountCard;

#[component]
pub fn Receive() -> Element {
    let mut store = use_context::<Store>();
    let mut busy = use_signal(|| false);
    let accounts = store.virtual_accounts();
    let wallets = store.wallets();
    let verified = store
        .profile
        .read()
        .as_ref()
        .map(|p| p.is_kyc_verified())
        .unwrap_or(false);
    let loading = *busy.read();
    let has_ngn = accounts.iter().any(|a| a.currency.eq_ignore_ascii_case("NGN"));
    let has_usd = accounts.iter().any(|a| a.currency.eq_ignore_ascii_case("USD"));

    fn create_account(mut store: Store, mut busy: Signal<bool>, currency: &'static str) {
        if *busy.peek() {
            return;
        }
        let holder = store
            .profile
            .read()
            .as_ref()
            .map(|p| p.id.clone())
            .unwrap_or_default();
        busy.set(true);
        spawn(async move {
            let reference = if currency == "USD" && !holder.is_empty() {
                Some(holder.as_str())
            } else {
                None
            };
            match store.api.create_virtual_account(currency, reference).await {
                Ok(account) => {
                    busy.set(false);
                    store.notify(
                        ToastKind::Success,
                        format!("{} account {} ready", account.currency, account.account_number),
                    );
                    store.load_dashboard();
                }
                Err(error) => {
                    busy.set(false);
                    if error.is_kyc_required() {
                        store.notify(ToastKind::Error, "Verify your identity to open accounts.");
                        store.go(Route::Kyc);
                    } else if error.code() == Some("bvn_required") {
                        store.notify(ToastKind::Error, error.message());
                        store.go(Route::Kyc);
                    } else {
                        store.notify(ToastKind::Error, error.message());
                    }
                }
            }
        });
    }

    rsx! {
        div { class: "screen",
            AppBar { title: "Receive".to_string(), back: true }
            h2 { class: "h2", "Receive money" }
            p { class: "small muted mt-8",
                "Share an account number for bank transfers, or a wallet address for crypto. Everything settles into your naira ledger."
            }

            if !verified {
                div { class: "mt-16",
                    Notice {
                        tone: "warn".to_string(),
                        text: "Verify your identity to open naira and USD accounts.".to_string(),
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Bank accounts".to_string() }
                if accounts.is_empty() {
                    EmptyState {
                        icon: "bank".to_string(),
                        title: "No account number yet".to_string(),
                        text: "Open a naira account in seconds and receive transfers from any Nigerian bank.".to_string(),
                    }
                } else {
                    for account in accounts.iter().cloned() {
                        AccountCard { account: account }
                    }
                }
                div { class: "btn-row mt-8",
                    if !has_ngn {
                        button {
                            class: "btn btn--primary btn--sm",
                            r#type: "button",
                            disabled: loading || !verified,
                            onclick: move |_| create_account(store, busy, "NGN"),
                            Icon { name: "plus", size: 16 }
                            "Open naira account"
                        }
                    }
                    if !has_usd {
                        button {
                            class: "btn btn--secondary btn--sm",
                            r#type: "button",
                            disabled: loading || !verified,
                            onclick: move |_| create_account(store, busy, "USD"),
                            Icon { name: "plus", size: 16 }
                            "Open USD account"
                        }
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Crypto addresses".to_string() }
                if wallets.is_empty() {
                    EmptyState {
                        icon: "wallet".to_string(),
                        title: "No wallet addresses".to_string(),
                        text: "Create a wallet address to receive USDT, USDC, BTC and more.".to_string(),
                    }
                    button {
                        class: "btn btn--secondary btn--sm mt-12",
                        r#type: "button",
                        onclick: move |_| store.go(Route::CreateWallet),
                        Icon { name: "plus", size: 16 }
                        "Create a wallet"
                    }
                } else {
                    for wallet in wallets.iter().cloned() {
                        div { class: "card", style: "margin-bottom:10px",
                            div { class: "row gap-12",
                                AssetGlyph { symbol: wallet.asset_symbol.clone(), size: 38 }
                                div { class: "col flex1",
                                    div { class: "row gap-8",
                                        span { class: "list-title", "{wallet.asset_symbol}" }
                                        NetworkGlyph { icon: wallet.network.clone(), label: wallet.network_name.clone(), size: 18 }
                                        span { class: "tiny muted", "{wallet.network_name}" }
                                    }
                                    span { class: "mono tiny muted mt-4", "{short_address(&wallet.address)}" }
                                }
                                button {
                                    class: "icon-btn",
                                    r#type: "button",
                                    onclick: {
                                        let id = wallet.id.clone();
                                        move |_| store.go(Route::WalletDetail { id: id.clone() })
                                    },
                                    Icon { name: "qr", size: 18 }
                                }
                            }
                            div { class: "row row--between mt-12",
                                span { class: "tiny muted", "Tap the QR button for the full address" }
                                CopyButton { text: wallet.address.clone() }
                            }
                        }
                    }
                }
            }

            div { class: "mt-16",
                Notice {
                    text: "Bank transfers land in your naira ledger within minutes. Crypto is credited after network confirmation.".to_string(),
                }
            }
        }
    }
}
