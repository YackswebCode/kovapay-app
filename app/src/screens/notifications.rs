//! Notifications: every activity event, security alert and platform update in
//! one feed, with filters and an unread count.

use dioxus::prelude::*;
use kovapay_client::format::relative_time;

use crate::components::{AppBar, EmptyState, Loading};
use crate::icons::Icon;
use crate::store::{Route, Store};

const FILTERS: [(&str, &str); 4] = [
    ("all", "All"),
    ("activity", "Activity"),
    ("security", "Security"),
    ("updates", "Updates"),
];

fn icon_for(kind: &str) -> &'static str {
    match kind {
        "deposit" | "crypto_receive" => "receive",
        "withdrawal" | "crypto_send" => "send",
        "account" => "bank",
        "identity" => "shield",
        "security" => "lock",
        _ => "bell",
    }
}

fn tint_for(kind: &str) -> &'static str {
    match kind {
        "security" => "background:rgba(255,142,134,.12);color:#FF8E86;border:1px solid rgba(255,142,134,.22);",
        "deposit" | "crypto_receive" => {
            "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);"
        }
        _ => "background:rgba(94,234,154,.10);color:#0E7A45;border:1px solid rgba(94,234,154,.16);",
    }
}

#[component]
fn NotificationCard(item: kovapay_client::Notification) -> Element {
    let mut store = use_context::<Store>();
    let unread = item.is_unread();
    let when = item
        .created_at
        .as_deref()
        .map(relative_time)
        .filter(|value| !value.is_empty())
        .unwrap_or_default();
    let icon = icon_for(&item.kind);
    let tint = tint_for(&item.kind);
    let kind = item.kind.clone();
    let id = item.id.clone();

    let open = move |_| {
        if unread {
            store.mark_notification_read(id.clone());
        }
        match kind.as_str() {
            "identity" => store.go(Route::Kyc),
            "account" => store.go(Route::Receive),
            "deposit" | "withdrawal" | "crypto_send" | "crypto_receive" => store.go(Route::Activity),
            _ => {}
        }
    };

    rsx! {
        button {
            class: "card card--flat notif-card",
            r#type: "button",
            style: "width:100%;text-align:left;margin-bottom:8px;display:flex;gap:12px;align-items:flex-start",
            onclick: open,
            div { class: "asset-tile asset-tile--sm", style: "{tint}", Icon { name: icon, size: 18 } }
            div { class: "col flex1",
                div { class: "row row--between",
                    span { class: "list-title", "{item.title}" }
                    if unread {
                        span { class: "notif-dot" }
                    }
                }
                p { class: "small muted mt-4", "{item.body}" }
                if !when.is_empty() {
                    span { class: "tiny muted mt-6", "{when}" }
                }
            }
        }
    }
}

#[component]
pub fn Notifications() -> Element {
    let mut store = use_context::<Store>();
    let mut filter = use_signal(|| "all".to_string());

    use_effect(move || {
        if store.notifications.read().is_empty() {
            store.load_notifications();
        }
    });

    let items = store.notifications.read().clone();
    let unread = *store.notifications_unread.read();
    let active = filter.read().clone();
    let visible: Vec<kovapay_client::Notification> = items
        .iter()
        .filter(|item| active == "all" || item.category() == active)
        .cloned()
        .collect();
    let loading = items.is_empty();
    let subtitle = if unread > 0 {
        format!("{unread} unread")
    } else if items.is_empty() {
        String::new()
    } else {
        "You're all caught up".to_string()
    };

    rsx! {
        div { class: "screen",
            div { class: "row row--between",
                AppBar { title: "Notifications".to_string(), back: true }
                if unread > 0 {
                    button {
                        class: "text-btn",
                        r#type: "button",
                        style: "flex:none;margin-right:4px",
                        onclick: move |_| store.mark_all_notifications_read(),
                        "Mark all read"
                    }
                }
            }

            if !subtitle.is_empty() {
                p { class: "small muted", "{subtitle}" }
            }

            div { class: "hstrip mt-12", style: "gap:8px;padding-bottom:4px",
                for (value, label) in FILTERS {
                    button {
                        class: if active == value { "chip chip--active" } else { "chip" },
                        r#type: "button",
                        onclick: move |_| filter.set(value.to_string()),
                        "{label}"
                    }
                }
            }

            div { class: "section",
                if loading {
                    Loading { text: "Loading your notifications".to_string() }
                } else if visible.is_empty() {
                    EmptyState {
                        icon: "bell".to_string(),
                        title: if items.is_empty() { "No notifications yet".to_string() } else { "Nothing in this filter".to_string() },
                        text: if items.is_empty() { "Deposits, payouts, security alerts and platform updates will show up here.".to_string() } else { "Try another filter to see the rest of your notifications.".to_string() },
                    }
                } else {
                    for item in visible.iter().cloned() {
                        NotificationCard { key: "{item.id}", item: item }
                    }
                }
            }

            div { class: "mt-16",
                button {
                    class: "btn btn--secondary btn--sm",
                    r#type: "button",
                    onclick: move |_| store.load_notifications(),
                    Icon { name: "refresh", size: 16 }
                    "Refresh"
                }
            }
        }
    }
}
