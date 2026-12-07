//! Sending crypto out of a wallet. The amount is quoted in naira before the PIN
//! approval so the user sees exactly what leaves the ledger.

use dioxus::prelude::*;
use kovapay_client::format::{crypto_amount, naira, short_address};
use kovapay_client::validation;

use crate::components::{AppBar, EmptyState, Field, KeyValue, Notice, SectionHead};
use crate::icons::{AssetGlyph, Icon};
use crate::scan::ScanSheet;
use crate::store::{PendingAction, Route, SendDraft, Store, ToastKind};

#[component]
pub fn Send() -> Element {
    let mut store = use_context::<Store>();
    let wallets = store.wallets();
    let initial = store.send_draft.read().clone();

    let mut network = use_signal(|| initial.network.clone());
    let mut asset = use_signal(|| initial.asset.clone());
    let mut address = use_signal(|| initial.address.clone());
    let mut amount = use_signal(|| initial.amount.clone());
    let mut note = use_signal(|| initial.note.clone());
    let mut step = use_signal(|| 0u8);
    let mut quote = use_signal(|| None::<kovapay_client::Quote>);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut scanning = use_signal(|| false);

    let chosen_asset = asset.read().clone();
    let chosen_network = network.read().clone();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let stage = *step.read();
    let preview = quote.read().clone();
    let available = store.ledger_balance();
    let address_text = address.read().clone();
    let amount_text = amount.read().clone();

    use_effect(move || {
        if asset.peek().is_empty() {
            if let Some(first) = store.wallets().first() {
                asset.set(first.asset_symbol.clone());
                network.set(first.network.clone());
            }
        }
    });

    let review = move |_| {
        if *busy.peek() {
            return;
        }
        let chain = network.read().clone();
        let symbol = asset.read().clone();
        let destination = address.read().trim().to_string();
        let value = amount.read().clone();
        if symbol.is_empty() || chain.is_empty() {
            error.set(Some("Choose a wallet to send from.".into()));
            return;
        }
        if !validation::address_valid(&chain, &destination) {
            error.set(Some("That address doesn't look right for this network.".into()));
            return;
        }
        if validation::parse_amount(&value).is_none() {
            error.set(Some("Enter an amount greater than zero.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match store.api.quote(&symbol, &value).await {
                Ok(quote_value) => {
                    busy.set(false);
                    quote.set(Some(quote_value));
                    step.set(1);
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    let confirm = move |_| {
        let chain = network.read().clone();
        let symbol = asset.read().clone();
        let destination = address.read().trim().to_string();
        let value = amount.read().trim().to_string();
        let memo = note.read().trim().to_string();
        let naira_value = quote
            .read()
            .as_ref()
            .map(|q| q.naira_value.clone())
            .unwrap_or_default();
        let draft = SendDraft {
            network: chain,
            asset: symbol,
            address: destination,
            amount: value,
            note: memo,
            naira_value,
        };
        store.send_draft.set(draft.clone());
        store.request_action(PendingAction::Send(draft));
    };

    let on_scan = move |raw: String| {
        scanning.set(false);
        match validation::parse_scanned_address(&raw) {
            Some(found) => {
                address.set(found.address);
                if let Some(value) = found.amount {
                    amount.set(value);
                }
                if let Some(hint) = found.network_hint {
                    if let Some(wallet) = store.wallets().into_iter().find(|w| w.network == hint) {
                        asset.set(wallet.asset_symbol.clone());
                        network.set(wallet.network.clone());
                    }
                }
                store.notify(ToastKind::Success, "Address scanned");
            }
            None => store.notify(ToastKind::Error, "That code isn't a wallet address."),
        }
    };

    if wallets.is_empty() {
        return rsx! {
            div { class: "screen",
                AppBar { title: "Send".to_string(), back: true }
                EmptyState {
                    icon: "send".to_string(),
                    title: "No wallet to send from".to_string(),
                    text: "Create a wallet, fund your naira ledger, then send crypto out.".to_string(),
                }
                button {
                    class: "btn btn--primary mt-16",
                    r#type: "button",
                    onclick: move |_| store.go(Route::CreateWallet),
                    "Create a wallet"
                }
            }
        };
    }

    rsx! {
        div { class: "screen",
            AppBar { title: "Send crypto".to_string(), back: true }

            if stage == 0 {
                h2 { class: "h2", "Send from your ledger" }
                p { class: "small muted mt-8",
                    "Available to spend: {naira(&available)}. Crypto is bought from your naira balance and sent on-chain."
                }

                div { class: "section",
                    SectionHead { title: "From".to_string() }
                    div { class: "row wrap gap-8",
                        for wallet in wallets.iter().cloned() {
                            button {
                                class: if chosen_asset == wallet.asset_symbol && chosen_network == wallet.network { "chip chip--active" } else { "chip" },
                                r#type: "button",
                                onclick: {
                                    let symbol = wallet.asset_symbol.clone();
                                    let chain = wallet.network.clone();
                                    move |_| {
                                        asset.set(symbol.clone());
                                        network.set(chain.clone());
                                    }
                                },
                                AssetGlyph { symbol: wallet.asset_symbol.clone(), size: 20 }
                                span { "{wallet.asset_symbol}" }
                                span { class: "tiny", style: "opacity:.7", "{wallet.network_name}" }
                            }
                        }
                    }
                }

                div { class: "stack mt-16",
                    div { class: "field",
                        div { class: "row row--between",
                            label { class: "field-label", "Destination address" }
                            button {
                                class: "text-btn",
                                r#type: "button",
                                onclick: move |_| scanning.set(true),
                                div { class: "row gap-4", Icon { name: "scan", size: 14 } span { "Scan" } }
                            }
                        }
                        Field {
                            label: String::new(),
                            value: address,
                            placeholder: "Paste the wallet address".to_string(),
                            mono: true,
                        }
                    }
                    Field {
                        label: format!("Amount in {chosen_asset}"),
                        value: amount,
                        placeholder: "0.00".to_string(),
                        hint: Some(format!("Network: {chosen_network}")),
                    }
                    Field {
                        label: "Note (optional)".to_string(),
                        value: note,
                        placeholder: "What is this for?".to_string(),
                    }
                }

                if !err.is_empty() {
                    div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
                }

                button {
                    class: "btn btn--primary mt-20",
                    r#type: "button",
                    disabled: loading,
                    onclick: review,
                    if loading { "Getting quote…" } else { "Review transfer" }
                }
                p { class: "tiny muted center mt-12",
                    "You'll confirm this transfer with your 4-digit PIN."
                }
            } else {
                h2 { class: "h2", "Review transfer" }
                p { class: "small muted mt-8", "Check the details before you approve with your PIN." }

                div { class: "card mt-20",
                    div { class: "row gap-12",
                        AssetGlyph { symbol: chosen_asset.clone(), size: 42 }
                        div { class: "col flex1",
                            span { class: "list-title", "{amount_text} {chosen_asset}" }
                            span { class: "list-sub", "{chosen_network}" }
                        }
                        span { class: "badge", "Send" }
                    }
                    div { class: "divider" }
                    KeyValue { label: "To".to_string(), value: short_address(&address_text) }
                    if let Some(preview) = preview.clone() {
                        KeyValue { label: "Rate".to_string(), value: format!("₦{} / {}", preview.rate, preview.from_asset) }
                        KeyValue { label: "Naira value".to_string(), value: naira(&preview.naira_value) }
                        KeyValue { label: "Network fee".to_string(), value: naira(&preview.fee) }
                        KeyValue { label: "Total debit".to_string(), value: naira(&preview.total_naira) }
                    }
                }

                if !err.is_empty() {
                    div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
                }

                div { class: "btn-row mt-20",
                    button {
                        class: "btn btn--secondary",
                        r#type: "button",
                        onclick: move |_| step.set(0),
                        "Back"
                    }
                    button {
                        class: "btn btn--primary",
                        r#type: "button",
                        onclick: confirm,
                        Icon { name: "lock", size: 17 }
                        "Confirm with PIN"
                    }
                }
                p { class: "tiny muted center mt-12",
                    "Transfers on-chain cannot be reversed."
                }
            }

            if *scanning.read() {
                ScanSheet { on_close: move |_| scanning.set(false), on_scan: on_scan }
            }
        }
    }
}

#[component]
pub fn SendSuccess() -> Element {
    let mut store = use_context::<Store>();
    let outcome = store.send_result.read().clone();
    let reference = outcome
        .as_ref()
        .map(|o| o.transaction.reference.clone())
        .unwrap_or_default();
    let status = outcome
        .as_ref()
        .map(|o| o.transaction.status.clone())
        .unwrap_or_else(|| "processing".into());
    let sent_amount = outcome
        .as_ref()
        .map(|o| format!("{} {}", crypto_amount(&o.transaction.amount), o.transaction.asset))
        .unwrap_or_default();
    let destination = outcome
        .as_ref()
        .map(|o| short_address(&o.transaction.destination))
        .unwrap_or_default();
    let naira_value = outcome
        .as_ref()
        .map(|o| naira(&o.quote.naira_value))
        .unwrap_or_default();

    rsx! {
        div { class: "screen",
            div { class: "col gap-8 center", style: "margin-top:44px",
                div { class: "success-burst", Icon { name: "check", size: 34 } }
                h2 { class: "h2", "Transfer submitted" }
                p { class: "small muted center", "The network is confirming your transfer. Your ledger is already up to date." }
            }
            div { class: "card mt-24",
                KeyValue { label: "Amount".to_string(), value: sent_amount }
                KeyValue { label: "To".to_string(), value: destination }
                KeyValue { label: "Naira value".to_string(), value: naira_value }
                KeyValue { label: "Status".to_string(), value: status }
                if !reference.is_empty() {
                    KeyValue { label: "Reference".to_string(), value: reference }
                }
            }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                onclick: move |_| {
                    store.send_result.set(None);
                    store.reset_to(Route::Home);
                    store.load_dashboard();
                },
                "Back to dashboard"
            }
            button {
                class: "btn btn--ghost mt-8",
                r#type: "button",
                onclick: move |_| {
                    store.send_result.set(None);
                    store.reset_to(Route::Activity);
                },
                "View activity"
            }
        }
    }
}
