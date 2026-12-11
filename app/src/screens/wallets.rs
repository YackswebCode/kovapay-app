//! Wallet addresses: the list, a full detail view with QR code, and creation.

use dioxus::prelude::*;
use kovapay_client::format::{crypto_amount, short_address};

use crate::components::{
    AppBar, CopyButton, EmptyState, Field, Loading, Notice, QrView, SectionHead, Sheet, Toggle,
};
use crate::icons::{AssetGlyph, Icon, NetworkGlyph};
use crate::platform;
use crate::store::{Route, Store, ToastKind};

#[component]
pub fn Wallets() -> Element {
    let mut store = use_context::<Store>();

    use_effect(move || {
        // Always refresh so newly-created wallets appear without logout/login.
        store.load_dashboard();
    });

    let wallets = store.wallets();
    let loading = store.dashboard.read().is_none();

    rsx! {
        div { class: "screen",
            AppBar { title: "Wallets".to_string() }
            div { class: "row row--between",
                div { class: "col",
                    h2 { class: "h2", "Wallet addresses" }
                    p { class: "small muted mt-4", "Receive crypto on any supported network" }
                }
                button {
                    class: "icon-btn",
                    r#type: "button",
                    onclick: move |_| store.go(Route::CreateWallet),
                    Icon { name: "plus", size: 19 }
                }
            }

            div { class: "mt-20",
                if loading {
                    Loading { text: "Loading wallets".to_string() }
                } else if wallets.is_empty() {
                    EmptyState {
                        icon: "wallet".to_string(),
                        title: "No wallets yet".to_string(),
                        text: "Create an address for USDT, USDC, BTC or any other supported asset.".to_string(),
                    }
                    button {
                        class: "btn btn--primary mt-16",
                        r#type: "button",
                        onclick: move |_| store.go(Route::CreateWallet),
                        Icon { name: "plus", size: 18 }
                        "Create your first wallet"
                    }
                } else {
                    for wallet in wallets.iter().cloned() {
                        button {
                            class: "card",
                            style: "width:100%;text-align:left;margin-bottom:10px",
                            r#type: "button",
                            onclick: {
                                let id = wallet.id.clone();
                                move |_| store.go(Route::WalletDetail { id: id.clone() })
                            },
                            div { class: "row gap-12",
                                AssetGlyph { symbol: wallet.asset_symbol.clone(), size: 42 }
                                div { class: "col flex1",
                                    div { class: "row gap-8 flex1",
                                        span { class: "list-title", "{wallet.asset_symbol}" }
                                        if !wallet.asset_name.is_empty() {
                                            span { class: "tiny muted", "{wallet.asset_name}" }
                                        }
                                    }
                                    div { class: "row gap-6 mt-4",
                                        NetworkGlyph { icon: wallet.network.clone(), label: wallet.network_name.clone(), size: 16 }
                                        span { class: "list-sub",
                                            if wallet.network_name.is_empty() { "{wallet.network}" } else { "{wallet.network_name}" }
                                        }
                                        if let Some(std) = wallet.token_standard.clone() {
                                            span { class: "tiny muted", "· {std}" }
                                        }
                                    }
                                    span { class: "mono tiny muted mt-4", "{short_address(&wallet.address)}" }
                                }
                                span { class: "chev", Icon { name: "chevron_right", size: 16 } }
                            }
                            if wallet.auto_convert {
                                div { class: "mt-12", span { class: "badge", "Auto-settles to naira" } }
                            }
                        }
                    }
                    button {
                        class: "btn btn--secondary mt-8",
                        r#type: "button",
                        onclick: move |_| store.go(Route::CreateWallet),
                        Icon { name: "plus", size: 18 }
                        "Create another wallet"
                    }
                }
            }
        }
    }
}

#[component]
pub fn WalletDetail() -> Element {
    let mut store = use_context::<Store>();
    let route = store.route.read().clone();
    let Route::WalletDetail { id } = route else {
        return rsx! {};
    };
    let mut balance = use_signal(|| None::<String>);
    let mut confirming = use_signal(|| false);
    let mut busy = use_signal(|| false);
    // The dashboard refresh that follows creation is async, so fall back to the
    // wallet the API just returned until the list includes it.
    let wallet = store
        .wallets()
        .into_iter()
        .find(|w| w.id == id)
        .or_else(|| {
            store
                .created_wallet
                .read()
                .clone()
                .filter(|w| w.id == id)
        });

    let wallet_id = id.clone();
    use_effect(move || {
        let wallet_id = wallet_id.clone();
        spawn(async move {
            if let Ok(info) = store.api.wallet_balance(&wallet_id).await {
                balance.set(Some(info.balance));
            }
        });
    });

    let Some(wallet) = wallet else {
        return rsx! {
            div { class: "screen",
                AppBar { title: "Wallet".to_string(), back: true }
                EmptyState {
                    icon: "wallet".to_string(),
                    title: "Wallet not found".to_string(),
                    text: "It may have been removed. Refresh your wallets and try again.".to_string(),
                }
            }
        };
    };
    let held = balance.read().clone();

    let remove = move |_| {
        if *busy.peek() {
            return;
        }
        busy.set(true);
        let wallet_id = id.clone();
        spawn(async move {
            match store.api.delete_wallet(&wallet_id).await {
                Ok(()) => {
                    busy.set(false);
                    confirming.set(false);
                    store.notify(ToastKind::Success, "Wallet removed");
                    store.load_dashboard();
                    store.back();
                }
                Err(error) => {
                    busy.set(false);
                    confirming.set(false);
                    store.notify(ToastKind::Error, error.message());
                }
            }
        });
    };

    let removing = *busy.read();

    rsx! {
        div { class: "screen",
            AppBar { title: wallet.asset_symbol.clone(), back: true }
            div { class: "col gap-8 center",
                AssetGlyph { symbol: wallet.asset_symbol.clone(), size: 56 }
                h2 { class: "h2",
                    if wallet.asset_name.is_empty() { "{wallet.asset_symbol}" } else { "{wallet.asset_name}" }
                }
                span { class: "tiny muted", "{wallet.asset_symbol}" }
                div { class: "row gap-8 mt-4",
                    NetworkGlyph { icon: wallet.network.clone(), label: wallet.network_name.clone(), size: 22 }
                    span { class: "badge badge--neutral",
                        if wallet.network_name.is_empty() { "{wallet.network}" } else { "{wallet.network_name}" }
                    }
                    if let Some(std) = wallet.token_standard.clone() {
                        span { class: "badge badge--neutral", "{std}" }
                    }
                }
                if let Some(held) = held.clone() {
                    span { class: "small muted mt-4", "Balance {crypto_amount(&held)} {wallet.asset_symbol}" }
                }
            }

            div { class: "mt-24",
                QrView { data: wallet.address.clone(), size: 250 }
            }


            div { class: "card mt-20",
                div { class: "eyebrow", "Your address" }
                p { class: "mono break mt-8", style: "font-size:13px;line-height:1.6", "{wallet.address}" }
                div { class: "row row--between mt-12",
                    if wallet.auto_convert {
                        span { class: "tiny muted", "Receipts settle to your naira ledger" }
                    } else {
                        span { class: "tiny muted", "Send only {wallet.asset_symbol} on {wallet.network_name}" }
                    }
                    CopyButton { text: wallet.address.clone() }
                }
            }

            div { class: "mt-16",
                Notice {
                    tone: "warn".to_string(),
                    text: format!("Only send {} on the {} network. Assets sent on another network cannot be recovered.", wallet.asset_symbol, wallet.network_name),
                }
            }

            div { class: "btn-row mt-20",
                button {
                    class: "btn btn--secondary",
                    r#type: "button",
                    onclick: move |_| store.go(Route::Send),
                    Icon { name: "send", size: 17 }
                    "Send"
                }
                button {
                    class: "btn btn--primary",
                    r#type: "button",
                    onclick: move |_| store.go(Route::Receive),
                    Icon { name: "receive", size: 17 }
                    "Receive"
                }
            }

            button {
                class: "text-btn mt-20 center",
                style: "color:#C63A3A",
                r#type: "button",
                onclick: move |_| confirming.set(true),
                "Remove this wallet"
            }

            if *confirming.read() {
                Sheet {
                    title: "Remove wallet?".to_string(),
                    on_close: move |_| confirming.set(false),
                    p { class: "small muted",
                        "The address will be retired. Make sure no funds are on their way to it before you continue."
                    }
                    div { class: "btn-row mt-20",
                        button { class: "btn btn--secondary", r#type: "button", onclick: move |_| confirming.set(false), "Keep it" }
                        button {
                            class: "btn btn--danger",
                            r#type: "button",
                            disabled: removing,
                            onclick: remove,
                            if removing { "Removing…" } else { "Remove wallet" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CreateWallet() -> Element {
    let mut store = use_context::<Store>();
    let mut network = use_signal(String::new);
    let mut asset = use_signal(String::new);
    let mut label = use_signal(String::new);
    let mut auto_convert = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    use_effect(move || {
        store.load_catalog();
    });

    let catalog = store.catalog.read().clone();
    let selected = network.read().clone();
    let networks = catalog
        .as_ref()
        .map(|c| c.networks.clone())
        .unwrap_or_default();
    let assets = catalog
        .as_ref()
        .filter(|_| !selected.is_empty())
        .map(|c| {
            c.assets_for(&selected)
                .into_iter()
                .cloned()
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let chosen_asset = asset.read().clone();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let converting = auto_convert();

    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let chain = network.read().clone();
        if chain.is_empty() {
            error.set(Some("Choose a network first.".into()));
            return;
        }
        let asset_value = asset.read().clone();
        let label_value = label.read().trim().to_string();
        let convert = *auto_convert.peek();
        error.set(None);
        busy.set(true);
        spawn(async move {
            let result = store
                .api
                .create_wallet(
                    &chain,
                    if asset_value.is_empty() { None } else { Some(asset_value.as_str()) },
                    if label_value.is_empty() { None } else { Some(label_value.as_str()) },
                    convert,
                )
                .await;
            busy.set(false);
            match result {
                Ok(wallet) => {
                    store.notify(ToastKind::Success, format!("{} wallet ready", wallet.asset_symbol));
                    // Keep the new wallet in state and refresh in the background, so the
                    // detail screen never shows "Wallet not found" before the list lands.
                    store.created_wallet.set(Some(wallet.clone()));
                    store.load_dashboard();
                    store.reset_to(Route::Wallets);
                    store.go(Route::WalletDetail { id: wallet.id });
                }
                Err(error_value) => {
                    let msg = error_value.message();
                    // Some providers return transient readback/funding wording after creation.
                    // Refresh and send the user to wallet list instead of hard-failing.
                    if msg.to_ascii_lowercase().contains("wallet not fund")
                        || msg.to_ascii_lowercase().contains("no wallet fund")
                        || msg.to_ascii_lowercase().contains("could not be read back")
                    {
                        store.load_dashboard();
                        store.notify(ToastKind::Info, "Wallet created. Refreshing your wallet list…");
                        store.reset_to(Route::Wallets);
                    } else if error_value.is_kyc_required() {
                        error.set(Some("Verify your identity before creating wallets.".into()));
                    } else {
                        error.set(Some(msg));
                    }
                }
            }
        });
    };

    rsx! {
        div { class: "screen",
            AppBar { title: "New wallet".to_string(), back: true }
            h2 { class: "h2", "Create a wallet address" }
            p { class: "small muted mt-8",
                "Pick the network first, then the asset you expect to receive. Every address settles into your naira ledger."
            }

            div { class: "section",
                SectionHead { title: "Network".to_string() }
                if networks.is_empty() {
                    Loading { text: "Loading networks".to_string() }
                } else {
                    div { class: "tile-grid",
                        for chain in networks.iter().cloned() {
                            button {
                                class: if selected == chain.id { "tile tile--active" } else { "tile" },
                                r#type: "button",
                                onclick: {
                                    let id = chain.id.clone();
                                    move |_| {
                                        network.set(id.clone());
                                        asset.set(String::new());
                                        platform::tap();
                                    }
                                },
                                NetworkGlyph { icon: chain.icon.clone(), label: chain.native_symbol.clone(), size: 28 }
                                span { class: "strong", "{chain.name}" }
                                span { class: "tiny muted", "{chain.native_symbol}" }
                            }
                        }
                    }
                }
            }

            if !assets.is_empty() {
                div { class: "section",
                    SectionHead {
                        title: "Asset".to_string(),
                        hint: format!(
                            "{} if none",
                            catalog
                                .as_ref()
                                .and_then(|c| c.network(&selected).map(|n| n.native_symbol.clone()))
                                .unwrap_or_default()
                        ),
                    }
                    div { class: "row wrap gap-8",
                        for item in assets.iter().cloned() {
                            button {
                                class: if chosen_asset == item.symbol { "chip chip--active" } else { "chip" },
                                r#type: "button",
                                onclick: {
                                    let symbol = item.symbol.clone();
                                    move |_| {
                                        let next = if *asset.peek() == symbol { String::new() } else { symbol.clone() };
                                        asset.set(next);
                                    }
                                },
                                AssetGlyph { symbol: item.symbol.clone(), size: 20 }
                                span { "{item.symbol}" }
                            }
                        }
                    }
                }
            }

            div { class: "section",
                Field {
                    label: "Label (optional)".to_string(),
                    value: label,
                    placeholder: "Salary, savings, client payments".to_string(),
                }
            }

            div { class: "card card--flat mt-16",
                Toggle {
                    label: "Auto-settle to naira".to_string(),
                    sub: "Any crypto received is converted into your naira ledger.".to_string(),
                    value: auto_convert,
                }
            }

            if !err.is_empty() {
                div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
            }

            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                disabled: loading || selected.is_empty(),
                onclick: submit,
                if loading {
                    "Creating wallet…"
                } else if converting {
                    "Create wallet"
                } else {
                    "Create address"
                }
            }
        }
    }
}
