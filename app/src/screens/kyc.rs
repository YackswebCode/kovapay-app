//! Identity verification. KovaPay requires a verified BVN, NIN or vNIN before
//! wallets, virtual accounts or payouts can be used.

use dioxus::prelude::*;
use kovapay_client::format::relative_time;

use crate::components::{AppBar, Field, Notice, SectionHead, Toggle};
use crate::icons::Icon;
use crate::store::{Route, Store, ToastKind};

const ID_TYPES: [(&str, &str, &str); 3] = [
    ("bvn", "BVN", "11 digits"),
    ("nin", "NIN", "11 digits"),
    ("vnin", "vNIN", "16 characters"),
];

#[component]
pub fn Kyc() -> Element {
    let mut store = use_context::<Store>();
    let mut id_type = use_signal(|| "bvn".to_string());
    let mut id_number = use_signal(String::new);
    let mut first_name = use_signal(String::new);
    let mut last_name = use_signal(String::new);
    let mut dob = use_signal(String::new);
    let mut consent = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut just_verified = use_signal(|| false);

    use_effect(move || {
        if store.kyc.read().is_none() {
            store.load_kyc();
        }
    });

    let status = store.kyc.read().clone();
    let verified = status.as_ref().map(|s| s.status == "verified").unwrap_or(false);
    let current_type = id_type.read().clone();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let is_consented = consent();
    let verified_at = status
        .as_ref()
        .and_then(|s| s.verified_at.clone())
        .map(|when| relative_time(&when))
        .unwrap_or_default();
    let masked = status
        .as_ref()
        .and_then(|s| s.id_masked.clone())
        .unwrap_or_default();
    let matched_name = status
        .as_ref()
        .and_then(|s| s.full_name.clone())
        .unwrap_or_default();

    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let kind = id_type.read().clone();
        let number = id_number.read().trim().to_string();
        let consenting = *consent.peek();
        let digits = number.chars().filter(|c| c.is_ascii_alphanumeric()).count();
        let expected = if kind == "vnin" { 16 } else { 11 };
        if digits != expected {
            error.set(Some(format!("Enter the {expected}-character {} number.", kind.to_uppercase())));
            return;
        }
        if !consenting {
            error.set(Some("Please authorise KovaPay to verify these details.".into()));
            return;
        }
        let first = first_name.read().trim().to_string();
        let last = last_name.read().trim().to_string();
        let birth = dob.read().trim().to_string();
        error.set(None);
        busy.set(true);
        spawn(async move {
            let result = store
                .api
                .verify_kyc(
                    &kind,
                    &number,
                    if first.is_empty() { None } else { Some(first) },
                    if last.is_empty() { None } else { Some(last) },
                    if birth.is_empty() { None } else { Some(birth) },
                )
                .await;
            busy.set(false);
            match result {
                Ok(status) => {
                    let ok = status.status == "verified";
                    store.kyc.set(Some(status));
                    if ok {
                        just_verified.set(true);
                        store.notify(ToastKind::Success, "Identity verified");
                        store.load_dashboard();
                    } else {
                        error.set(Some("We could not verify those details. Check them and try again.".into()));
                    }
                }
                Err(error_value) => error.set(Some(error_value.message())),
            }
        });
    };

    rsx! {
        div { class: "screen",
            AppBar { title: "Identity".to_string(), back: !store.route.read().is_public() }
            if verified {
                div { class: "col gap-8 center mt-8",
                    div { class: "success-burst", Icon { name: "shield", size: 30 } }
                    h2 { class: "h2", "You're verified" }
                    p { class: "small muted", "Full access to wallets, virtual accounts and payouts." }
                }
                div { class: "card mt-20",
                    div { class: "kv",
                        span { class: "kv-key", "Name" }
                        span { class: "kv-val", "{matched_name}" }
                    }
                    div { class: "kv",
                        span { class: "kv-key", "ID" }
                        span { class: "kv-val mono", "{masked}" }
                    }
                    if !verified_at.is_empty() {
                        div { class: "kv",
                            span { class: "kv-key", "Verified" }
                            span { class: "kv-val", "{verified_at}" }
                        }
                    }
                }
                button {
                    class: "btn btn--primary mt-20",
                    r#type: "button",
                    onclick: move |_| {
                        if *store.route.read() == Route::Kyc {
                            store.reset_to(Route::Home);
                            store.load_dashboard();
                        } else {
                            store.back();
                        }
                    },
                    if *just_verified.read() { "Go to dashboard" } else { "Continue" }
                }
            } else {
                h2 { class: "h2", "Verify your identity" }
                p { class: "small muted mt-8",
                    "Nigerian regulation requires a quick identity check before you can move money. It takes one step."
                }
                div { class: "mt-20",
                    Notice {
                        text: "Your ID number is sent to KovaPay for verification and is never stored in full on this device.".to_string(),
                    }
                }
                div { class: "section",
                    SectionHead { title: "ID type".to_string() }
                    div { class: "tile-grid",
                        for (value, label, hint) in ID_TYPES {
                            button {
                                class: if current_type == value { "tile tile--active" } else { "tile" },
                                r#type: "button",
                                onclick: move |_| id_type.set(value.to_string()),
                                span { class: "strong", "{label}" }
                                span { class: "tiny muted", "{hint}" }
                            }
                        }
                    }
                }
                div { class: "stack mt-16",
                    Field {
                        label: "ID number".to_string(),
                        value: id_number,
                        placeholder: if current_type == "vnin" { "16-character vNIN".to_string() } else { "11-digit number".to_string() },
                        mono: true,
                    }
                    div { class: "row gap-10",
                        div { class: "flex1",
                            Field {
                                label: "First name".to_string(),
                                value: first_name,
                                placeholder: "Adaeze".to_string(),
                            }
                        }
                        div { class: "flex1",
                            Field {
                                label: "Last name".to_string(),
                                value: last_name,
                                placeholder: "Okonkwo".to_string(),
                            }
                        }
                    }
                    Field {
                        label: "Date of birth (optional)".to_string(),
                        value: dob,
                        placeholder: "1994-08-12".to_string(),
                        hint: Some("Helps match your record on the first try.".to_string()),
                    }
                }
                div { class: "mt-12",
                    Toggle {
                        label: "I authorise this verification".to_string(),
                        sub: "KovaPay will confirm these details with the national identity registry.".to_string(),
                        value: consent,
                    }
                }
                if !err.is_empty() {
                    div { class: "mt-8", Notice { text: err.clone(), tone: "danger".to_string() } }
                }
                button {
                    class: "btn btn--primary mt-16",
                    r#type: "button",
                    disabled: loading || !is_consented,
                    onclick: submit,
                    if loading { "Verifying…" } else { "Verify identity" }
                }
                p { class: "tiny muted center mt-12",
                    "Having trouble? Contact support@kovapay.online"
                }
            }
        }
    }
}
