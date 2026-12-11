//! The dashboard: ledger balance, quick actions, accounts and recent activity.

use dioxus::prelude::*;
use chrono::Timelike;
use kovapay_client::format::{naira, short_address};

use crate::components::{
    AppBar, CopyButton, EmptyState, Notice, QuickAction, SectionHead, TransactionRow,
};
use crate::icons::{AssetGlyph, Icon, NetworkGlyph};
use crate::platform;
use crate::store::{Route, Store};

#[component]
pub fn Home() -> Element {
    let mut store = use_context::<Store>();

    use_effect(move || {
        if store.dashboard.read().is_none() {
            store.load_dashboard();
        }
    });

    let dashboard = store.dashboard.read().clone();
    let profile = store
        .profile
        .read()
        .clone()
        .or_else(|| dashboard.as_ref().map(|d| d.profile.clone()))
        .unwrap_or_default();
    let hide = store.prefs.read().hide_balance;
    let balance = store.ledger_balance();
    let accounts = store.virtual_accounts();
    let wallets = store.wallets();
    let recent = store.recent();
    let verified = profile.is_kyc_verified();
    let first_name = profile.first_name();
    let initials = profile.initials();
    let hour = chrono::Local::now().hour();
    let greeting = if hour < 12 {
        "Good morning"
    } else if hour < 17 {
        "Good afternoon"
    } else {
        "Good evening"
    };
    let loading = dashboard.is_none();
    let unread = *store.notifications_unread.read();

    rsx! {
        div { class: "screen",
            div { class: "row row--between", style: "margin-bottom:18px",
                div { class: "row gap-10",
                    div { class: "avatar", "{initials}" }
                    div { class: "col",
                        span { class: "tiny muted", "{greeting}" }
                        span { class: "strong", "{first_name}" }
                    }
                }
                div { class: "row gap-8",
                    div { class: "bell-wrap",
                        button {
                            class: "icon-btn",
                            r#type: "button",
                            aria_label: "Notifications",
                            onclick: move |_| {
                                platform::tap();
                                store.go(Route::Notifications);
                            },
                            Icon { name: "bell", size: 18 }
                        }
                        if unread > 0 {
                            span { class: "bell-badge", if unread > 9 { "9+" } else { "{unread}" } }
                        }
                    }
                    button {
                        class: "icon-btn",
                        r#type: "button",
                        aria_label: "Refresh",
                        onclick: move |_| {
                            platform::tap();
                            store.load_dashboard();
                        },
                        Icon { name: "refresh", size: 18 }
                    }
                }
            }

            div { class: "balance-card",
                div { class: "row row--between",
                    span { class: "balance-label", if hide { "Balance hidden" } else { "Naira ledger" } }
                    button {
                        class: "icon-btn icon-btn--dark",
                        style: "width:32px;height:32px;border-radius:10px",
                        r#type: "button",
                        onclick: move |_| {
                            let next = !store.prefs.read().hide_balance;
                            store.prefs.with_mut(|p| p.hide_balance = next);
                            store.save_prefs();
                        },
                        Icon { name: if hide { "eye" } else { "eye_off" }, size: 16 }
                    }
                }
                div { class: "balance-value mt-8",
                    if hide { "₦••••••" } else { "{naira(&balance)}" }
                }
                div { class: "balance-sub mt-4", "Settled from all crypto received" }
                div { class: "balance-actions",
                    button {
                        class: "btn btn--dark btn--sm",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Send),
                        Icon { name: "send", size: 16 }
                        "Send"
                    }
                    button {
                        class: "btn btn--dark btn--sm",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Receive),
                        Icon { name: "receive", size: 16 }
                        "Receive"
                    }
                    button {
                        class: "btn btn--dark btn--sm",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Withdraw),
                        Icon { name: "bank", size: 16 }
                        "Withdraw"
                    }
                }
            }

            if !verified {
                div { class: "mt-16",
                    Notice {
                        tone: "warn".to_string(),
                        text: "Verify your identity to create wallets, receive crypto and withdraw to your bank.".to_string(),
                    }
                    button {
                        class: "btn btn--secondary btn--sm mt-8",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Kyc),
                        "Verify identity"
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Your accounts".to_string(), hint: if accounts.is_empty() { String::new() } else { format!("{}", accounts.len()) } }
                if accounts.is_empty() {
                    button {
                        class: "card card--flat",
                        style: "width:100%;text-align:left;border-style:dashed",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Receive),
                        div { class: "row gap-12",
                            div {
                                class: "asset-tile",
                                style: "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);",
                                Icon { name: "bank", size: 20 }
                            }
                            div { class: "col flex1",
                                span { class: "list-title", "Open a naira account" }
                                span { class: "list-sub", "Your own account number for bank transfers" }
                            }
                            span { class: "chev", Icon { name: "chevron_right", size: 16 } }
                        }
                    }
                } else {
                    for account in accounts.iter().cloned() {
                        button {
                            class: "card card--flat",
                            style: "width:100%;text-align:left;margin-bottom:8px",
                            r#type: "button",
                            onclick: move |_| store.go(Route::Receive),
                            div { class: "row row--between",
                                div { class: "col",
                                    span { class: "list-sub", "{account.bank_name}" }
                                    span { class: "mono strong", style: "font-size:17px;letter-spacing:.02em", "{account.account_number}" }
                                    span { class: "tiny muted mt-4", "{account.account_name}" }
                                }
                                span { class: "badge", "{account.currency}" }
                            }
                        }
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Wallet addresses".to_string(), hint: if wallets.is_empty() { String::new() } else { format!("{}", wallets.len()) } }
                if wallets.is_empty() {
                    EmptyState {
                        icon: "wallet".to_string(),
                        title: "No wallet addresses yet".to_string(),
                        text: "Create a wallet to receive crypto on any supported network.".to_string(),
                    }
                    button {
                        class: "btn btn--secondary btn--sm mt-12",
                        r#type: "button",
                        onclick: move |_| store.go(Route::CreateWallet),
                        Icon { name: "plus", size: 16 }
                        "Create a wallet"
                    }
                } else {
                    div { class: "hstrip",
                        for wallet in wallets.iter().cloned() {
                            button {
                                class: "mini-card",
                                style: "text-align:left",
                                r#type: "button",
                                onclick: {
                                    let id = wallet.id.clone();
                                    move |_| store.go(Route::WalletDetail { id: id.clone() })
                                },
                                div { class: "row row--between",
                                    AssetGlyph { symbol: wallet.asset_symbol.clone(), size: 30 }
                                    NetworkGlyph { icon: wallet.network.clone(), label: wallet.network_name.clone(), size: 22 }
                                }
                                div { class: "row gap-6 mt-10",
                                    span { class: "list-title", "{wallet.asset_symbol}" }
                                    if !wallet.asset_name.is_empty() {
                                        span { class: "tiny muted flex1", "{wallet.asset_name}" }
                                    }
                                }
                                div { class: "tiny muted mt-4",
                                    if wallet.network_name.is_empty() { "{wallet.network}" } else { "on {wallet.network_name}" }
                                    if let Some(std) = wallet.token_standard.clone() {
                                        " · {std}"
                                    }
                                }
                                div { class: "mono tiny muted mt-4", "{short_address(&wallet.address)}" }
                            }
                        }
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Recent activity".to_string(), hint: "Last 30 days".to_string() }
                if loading {
                    div { class: "skeleton", style: "height:56px;margin-bottom:8px" }
                    div { class: "skeleton", style: "height:56px" }
                } else if recent.is_empty() {
                    EmptyState {
                        icon: "activity".to_string(),
                        title: "Nothing here yet".to_string(),
                        text: "Received crypto and naira transfers will show up here.".to_string(),
                    }
                } else {
                    for tx in recent.iter().cloned() {
                        TransactionRow { tx: tx }
                    }
                    button {
                        class: "text-btn mt-12",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Activity),
                        "See all activity"
                    }
                }
            }
        }
    }
}

/// Small reusable card that shows a single virtual account with copy support.
#[component]
pub fn AccountCard(account: kovapay_client::VirtualAccount) -> Element {
    let mut store = use_context::<Store>();
    let currency = account.currency.to_ascii_uppercase();
    rsx! {
        div { class: "card", style: "margin-bottom:10px",
            div { class: "row row--between",
                div { class: "row gap-10",
                    div {
                        class: "asset-tile asset-tile--sm",
                        style: "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);",
                        Icon { name: "bank", size: 18 }
                    }
                    div { class: "col",
                        span { class: "tiny muted", "{account.bank_name}" }
                        span { class: "strong mono", "{account.account_number}" }
                    }
                }
                span { class: "badge", "{currency}" }
            }
            div { class: "row row--between mt-12",
                span { class: "small muted flex1", "{account.account_name}" }
                CopyButton { text: account.account_number.clone() }
            }
            if store.is_sandbox() {
                button {
                    class: "text-btn mt-8",
                    r#type: "button",
                    onclick: {
                        let number = account.account_number.clone();
                        move |_| {
                            let number = number.clone();
                            spawn(async move {
                                match store.api.sandbox_fund(&number, "5000").await {
                                    Ok(()) => {
                                        store.notify(crate::store::ToastKind::Success, "Sandbox funded with ₦5,000");
                                        store.load_dashboard();
                                    }
                                    Err(error) => store.notify(crate::store::ToastKind::Error, error.message()),
                                }
                            });
                        }
                    },
                    "Fund with sandbox ₦5,000"
                }
            }
        }
    }
}

#[component]
pub fn Activity() -> Element {
    let mut store = use_context::<Store>();
    let mut items = use_signal(Vec::<kovapay_client::Transaction>::new);
    let mut loaded = use_signal(|| false);
    let mut busy = use_signal(|| false);
    let mut has_more = use_signal(|| false);
    let tick = store.refresh_tick;

    use_effect(move || {
        let _ = tick.read();
        spawn(async move {
            if *busy.peek() {
                return;
            }
            busy.set(true);
            match store.api.transactions(30, 0).await {
                Ok(page) => {
                    has_more.set(page.has_more);
                    items.set(page.items);
                    loaded.set(true);
                }
                Err(error) => {
                    if error.is_unauthorized() {
                        store.fail(error);
                    } else {
                        store.notify(crate::store::ToastKind::Error, error.message());
                    }
                }
            }
            busy.set(false);
        });
    });

    let list = items.read().clone();
    let mut groups: Vec<(String, Vec<kovapay_client::Transaction>)> = Vec::new();
    for tx in &list {
        let label = tx
            .occurred_at
            .as_deref()
            .map(kovapay_client::format::day_label)
            .unwrap_or_else(|| "Earlier".into());
        match groups.last_mut() {
            Some((existing, bucket)) if *existing == label => bucket.push(tx.clone()),
            _ => groups.push((label, vec![tx.clone()])),
        }
    }
    let loading = *busy.read() || !*loaded.read();
    let more = *has_more.read();

    let load_more = move |_| {
        if *busy.peek() {
            return;
        }
        let offset = items.read().len() as u32;
        busy.set(true);
        spawn(async move {
            match store.api.transactions(30, offset).await {
                Ok(page) => {
                    has_more.set(page.has_more);
                    items.with_mut(|all| all.extend(page.items));
                }
                Err(error) => store.notify(crate::store::ToastKind::Error, error.message()),
            }
            busy.set(false);
        });
    };

    rsx! {
        div { class: "screen",
            AppBar { title: "Activity".to_string() }
            div { class: "row row--between",
                div { class: "col",
                    h2 { class: "h2", "All activity" }
                    p { class: "small muted mt-4", "Crypto, conversions and bank payouts" }
                }
                button {
                    class: "icon-btn",
                    r#type: "button",
                    onclick: move |_| store.load_dashboard(),
                    Icon { name: "refresh", size: 18 }
                }
            }
            div { class: "mt-20",
                if loading {
                    crate::components::Loading { text: "Loading your activity".to_string() }
                } else if list.is_empty() {
                    EmptyState {
                        icon: "activity".to_string(),
                        title: "No transactions yet".to_string(),
                        text: "Once money moves in or out it will appear here.".to_string(),
                    }
                } else {
                    for (label, bucket) in groups {
                        div { class: "section-head", style: "margin-top:18px",
                            span { class: "eyebrow", "{label}" }
                        }
                        div { class: "card card--flat", style: "padding:2px 14px",
                            for tx in bucket.iter().cloned() {
                                TransactionRow { tx: tx }
                            }
                        }
                    }
                    if more {
                        button {
                            class: "btn btn--secondary mt-16",
                            r#type: "button",
                            onclick: load_more,
                            "Load more"
                        }
                    }
                }
            }
        }
    }
}
