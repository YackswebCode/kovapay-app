//! Profile, security settings and account closure.

use dioxus::prelude::*;
use kovapay_client::format::relative_time;

use crate::components::{AppBar, Field, KeyValue, Notice, SectionHead, Sheet, Toggle};
use crate::icons::Icon;
use crate::store::{PendingAction, Route, Store, ToastKind};

#[component]
fn SettingRow(
    icon: &'static str,
    label: String,
    #[props(default)] value: String,
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        button {
            class: "list-row",
            r#type: "button",
            onclick: move |_| on_click.call(()),
            div {
                class: "asset-tile asset-tile--sm",
                style: "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);",
                Icon { name: icon, size: 17 }
            }
            div { class: "col flex1",
                span { class: "list-title", "{label}" }
                if !value.is_empty() {
                    span { class: "list-sub", "{value}" }
                }
            }
            span { class: "chev", Icon { name: "chevron_right", size: 16 } }
        }
    }
}

#[component]
pub fn Profile() -> Element {
    let mut store = use_context::<Store>();
    let profile = store.profile.read().clone().unwrap_or_default();
    let verified = profile.is_kyc_verified();
    let mut hide = use_signal(|| store.prefs.read().hide_balance);
    let mut push = use_signal(|| store.prefs.read().push_enabled);
    let mut working = use_signal(|| false);
    let mut confirming = use_signal(|| false);

    use_effect(move || {
        store.set_prefs(hide(), push());
    });

    let sign_out = move |_| {
        if *working.peek() {
            return;
        }
        working.set(true);
        spawn(async move {
            let _ = store.api.logout(false).await;
            working.set(false);
            confirming.set(false);
            store.sign_out_local();
            store.reset_to(Route::Welcome);
            store.notify(ToastKind::Info, "You've been signed out.");
        });
    };

    let kyc_value = if verified {
        profile
            .kyc_id_masked
            .clone()
            .map(|masked| format!("Verified · {masked}"))
            .unwrap_or_else(|| "Verified".to_string())
    } else if profile.kyc_status.is_empty() {
        "Not started".to_string()
    } else {
        profile.kyc_status.clone()
    };
    let signed_up = profile
        .created_at
        .as_deref()
        .map(relative_time)
        .unwrap_or_default();
    let signing_out = *working.read();

    rsx! {
        div { class: "screen",
            AppBar { title: "Profile".to_string() }

            div { class: "card",
                div { class: "row gap-12",
                    div { class: "avatar", style: "width:52px;height:52px;font-size:16px", "{profile.initials()}" }
                    div { class: "col flex1",
                        span { class: "h3", "{profile.full_name}" }
                        span { class: "small muted", "{profile.email}" }
                    }
                    if verified {
                        span { class: "badge", Icon { name: "shield", size: 11 } "Verified" }
                    } else {
                        span { class: "badge badge--warn", "Unverified" }
                    }
                }
                if !signed_up.is_empty() {
                    p { class: "tiny muted mt-12", "Member since {signed_up}" }
                }
            }

            div { class: "section",
                SectionHead { title: "Account".to_string() }
                div { class: "card card--flat", style: "padding:2px 14px",
                    SettingRow {
                        icon: "shield",
                        label: "Identity verification".to_string(),
                        value: kyc_value,
                        on_click: move |_| store.go(Route::Kyc),
                    }
                    SettingRow {
                        icon: "bell",
                        label: "Notifications".to_string(),
                        value: if *store.notifications_unread.read() > 0 {
                            format!("{} unread", *store.notifications_unread.read())
                        } else {
                            "Activity, security and updates".to_string()
                        },
                        on_click: move |_| store.go(Route::Notifications),
                    }
                    SettingRow {
                        icon: "lock",
                        label: "Security".to_string(),
                        value: "PIN, password, devices".to_string(),
                        on_click: move |_| store.go(Route::Security),
                    }
                    SettingRow {
                        icon: "wallet",
                        label: "Wallets".to_string(),
                        value: format!("{} address(es)", store.wallets().len()),
                        on_click: move |_| store.go(Route::Wallets),
                    }
                    SettingRow {
                        icon: "bank",
                        label: "Receive accounts".to_string(),
                        value: format!("{} account(s)", store.virtual_accounts().len()),
                        on_click: move |_| store.go(Route::Receive),
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Preferences".to_string() }
                div { class: "card card--flat", style: "padding:2px 14px",
                    Toggle {
                        label: "Hide balance on the dashboard".to_string(),
                        sub: "Useful when someone else can see your screen.".to_string(),
                        value: hide,
                    }
                    Toggle {
                        label: "Push notifications".to_string(),
                        sub: "Credit, payout and security alerts.".to_string(),
                        value: push,
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "About".to_string() }
                div { class: "card card--flat", style: "padding:6px 14px",
                    KeyValue { label: "Support".to_string(), value: "support@kovapay.online".to_string() }
                }
            }

            div { class: "mt-auto" }
            button {
                class: "btn btn--secondary mt-20",
                r#type: "button",
                onclick: move |_| confirming.set(true),
                Icon { name: "logout", size: 18 }
                if signing_out { "Signing out…" } else { "Sign out" }
            }

            button {
                class: "text-btn mt-16 center",
                style: "color:#FF8E86",
                r#type: "button",
                onclick: move |_| store.go(Route::CloseAccount),
                "Close my KovaPay account"
            }

            if *confirming.read() {
                Sheet {
                    title: "Sign out?".to_string(),
                    on_close: move |_| confirming.set(false),
                    p { class: "small muted",
                        "You'll need your password and PIN to sign back in on this device."
                    }
                    div { class: "btn-row mt-20",
                        button { class: "btn btn--secondary", r#type: "button", onclick: move |_| confirming.set(false), "Stay signed in" }
                        button { class: "btn btn--danger", r#type: "button", onclick: sign_out, "Sign out" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn Security() -> Element {
    let mut store = use_context::<Store>();
    let mut overview = use_signal(|| None::<kovapay_client::SecurityOverview>);
    let mut current = use_signal(String::new);
    let mut new_password = use_signal(String::new);
    let mut confirm = use_signal(String::new);
    let mut pin = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut show_password_form = use_signal(|| false);

    use_effect(move || {
        spawn(async move {
            if let Ok(info) = store.api.security().await {
                overview.set(Some(info));
            }
        });
    });

    let sessions = overview
        .read()
        .as_ref()
        .map(|o| o.sessions.clone())
        .unwrap_or_default();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let password_open = *show_password_form.read();
    let pin_set = store
        .profile
        .read()
        .as_ref()
        .map(|p| p.pin_set)
        .unwrap_or(false);

    let submit_password = move |_| {
        if *busy.peek() {
            return;
        }
        let old = current.read().clone();
        let next = new_password.read().clone();
        let again = confirm.read().clone();
        let pin_value = pin.read().clone();
        if old.is_empty() {
            error.set(Some("Enter your current password.".into()));
            return;
        }
        if next != again {
            error.set(Some("The new passwords don't match.".into()));
            return;
        }
        if pin_value.chars().count() != 4 {
            error.set(Some("Enter your 4-digit PIN to authorise the change.".into()));
            return;
        }
        let email = store
            .profile
            .read()
            .as_ref()
            .map(|p| p.email.clone())
            .unwrap_or_default();
        if !kovapay_client::validation::password_valid(&next, &email) {
            error.set(Some("Your new password does not meet the requirements yet.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match store.api.change_password(&old, &next, &pin_value).await {
                Ok(()) => {
                    busy.set(false);
                    current.set(String::new());
                    new_password.set(String::new());
                    confirm.set(String::new());
                    pin.set(String::new());
                    show_password_form.set(false);
                    store.notify(ToastKind::Success, "Password updated");
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    rsx! {
        div { class: "screen",
            AppBar { title: "Security".to_string(), back: true }
            h2 { class: "h2", "Security" }
            p { class: "small muted mt-8", "Your PIN and password protect every payment on this account." }

            div { class: "section",
                SectionHead { title: "Sign-in".to_string() }
                div { class: "card card--flat", style: "padding:2px 14px",
                    SettingRow {
                        icon: "lock",
                        label: if pin_set { "Change your PIN".to_string() } else { "Set a PIN".to_string() },
                        value: "4 digits, asked for every payment".to_string(),
                        on_click: move |_| store.go(Route::SetupPin { change: pin_set }),
                    }
                    button {
                        class: "list-row",
                        r#type: "button",
                        onclick: move |_| {
                            let next = !*show_password_form.peek();
                            show_password_form.set(next);
                        },
                        div {
                            class: "asset-tile asset-tile--sm",
                            style: "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);",
                            Icon { name: "key", size: 17 }
                        }
                        div { class: "col flex1",
                            span { class: "list-title", "Change password" }
                            span { class: "list-sub", "Needs your current password and PIN" }
                        }
                        span { class: "chev", Icon { name: if password_open { "chevron_down" } else { "chevron_right" }, size: 16 } }
                    }
                }

                if password_open {
                    div { class: "card mt-12",
                        div { class: "stack",
                            Field { label: "Current password".to_string(), value: current, placeholder: "Current password".to_string(), secure: true }
                            Field { label: "New password".to_string(), value: new_password, placeholder: "At least 8 characters".to_string(), secure: true }
                            Field { label: "Confirm new password".to_string(), value: confirm, placeholder: "Repeat it".to_string(), secure: true }
                            Field { label: "PIN".to_string(), value: pin, placeholder: "4 digits".to_string(), secure: true, mono: true }
                        }
                        if !err.is_empty() {
                            div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
                        }
                        button {
                            class: "btn btn--primary mt-16",
                            r#type: "button",
                            disabled: loading,
                            onclick: submit_password,
                            if loading { "Updating…" } else { "Update password" }
                        }
                    }
                }
            }

            div { class: "section",
                SectionHead { title: "Devices".to_string(), hint: format!("{} active", sessions.len()) }
                if sessions.is_empty() {
                    p { class: "small muted", "No other devices are signed in." }
                } else {
                    for session in sessions.iter().cloned() {
                        div { class: "card card--flat", style: "margin-bottom:8px",
                            div { class: "row gap-12",
                                div {
                                    class: "asset-tile asset-tile--sm",
                                    style: "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);",
                                    Icon { name: "devices", size: 17 }
                                }
                                div { class: "col flex1",
                                    span { class: "list-title",
                                        {session.device_name.clone().unwrap_or_else(|| "KovaPay app".into())}
                                        if session.current { " · this device" }
                                    }
                                    span { class: "list-sub",
                                        {session.last_used_at.clone().as_deref().map(relative_time).unwrap_or_default()}
                                        if let Some(ip) = session.ip_address.clone() { " · {ip}" }
                                    }
                                }
                                if !session.current {
                                    button {
                                        class: "text-btn",
                                        r#type: "button",
                                        onclick: {
                                            let id = session.id.clone();
                                            move |_| {
                                                let id = id.clone();
                                                spawn(async move {
                                                    match store.api.revoke_session(&id).await {
                                                        Ok(()) => {
                                                            store.notify(ToastKind::Success, "Device signed out");
                                                            if let Ok(info) = store.api.security().await {
                                                                overview.set(Some(info));
                                                            }
                                                        }
                                                        Err(error) => store.notify(ToastKind::Error, error.message()),
                                                    }
                                                });
                                            }
                                        },
                                        "Sign out"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "mt-16",
                Notice {
                    text: "KovaPay will never ask for your password or PIN by email, phone or chat.".to_string(),
                }
            }
        }
    }
}

#[component]
pub fn CloseAccount() -> Element {
    let mut store = use_context::<Store>();
    let mut password = use_signal(String::new);
    let mut reason = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut confirming = use_signal(|| false);
    let balance = store.ledger_balance();
    let err = error.read().clone().unwrap_or_default();
    let has_balance = balance
        .parse::<f64>()
        .map(|value| value > 0.5)
        .unwrap_or(false);

    let submit = move |_| {
        let pass = password.read().clone();
        if pass.is_empty() {
            error.set(Some("Enter your password to continue.".into()));
            return;
        }
        if has_balance {
            error.set(Some("Withdraw your available balance before closing your account.".into()));
            return;
        }
        let memo = reason.read().trim().to_string();
        store.request_action(PendingAction::CloseAccount {
            password: pass,
            reason: if memo.is_empty() { None } else { Some(memo) },
        });
        confirming.set(true);
    };

    rsx! {
        div { class: "screen",
            AppBar { title: "Close account".to_string(), back: true }
            h2 { class: "h2", "Close your KovaPay account" }
            p { class: "small muted mt-8", "This is permanent. Read what happens before you continue." }

            div { class: "card mt-20",
                div { class: "kb",
                    KeyValue { label: "Wallet addresses".to_string(), value: "Deleted and disabled".to_string() }
                    KeyValue { label: "Virtual accounts".to_string(), value: "Closed".to_string() }
                    KeyValue { label: "Transaction history".to_string(), value: "Removed".to_string() }
                    KeyValue { label: "Sign-in access".to_string(), value: "Revoked everywhere".to_string() }
                }
            }

            if has_balance {
                div { class: "mt-16",
                    Notice {
                        tone: "warn".to_string(),
                        text: format!("You still have {} in your ledger. Withdraw it first, then come back.", kovapay_client::format::naira(&balance)),
                    }
                }
            }

            div { class: "stack mt-20",
                Field {
                    label: "Password".to_string(),
                    value: password,
                    placeholder: "Your current password".to_string(),
                    secure: true,
                }
                Field {
                    label: "Why are you leaving? (optional)".to_string(),
                    value: reason,
                    placeholder: "This helps us improve".to_string(),
                }
            }

            if !err.is_empty() {
                div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
            }

            button {
                class: "btn btn--danger mt-20",
                r#type: "button",
                disabled: has_balance || *confirming.read(),
                onclick: submit,
                "Close my account"
            }
            p { class: "tiny muted center mt-12",
                "You'll confirm with your PIN. Data required by regulation may be retained."
            }
        }
    }
}
