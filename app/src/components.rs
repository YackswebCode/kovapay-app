use dioxus::prelude::*;
use kovapay_client::format::{crypto_amount, naira, relative_time};
use kovapay_client::Transaction;

use crate::icons::{AssetGlyph, Icon};
use crate::platform;
use crate::store::{Route, Store, ToastKind};

#[component]
pub fn AppBar(title: String, #[props(default)] back: bool, #[props(default)] dark: bool) -> Element {
    let mut store = use_context::<Store>();
    rsx! {
        div { class: "topbar",
            if back {
                button {
                    class: if dark { "icon-btn icon-btn--dark" } else { "icon-btn" },
                    r#type: "button",
                    onclick: move |_| store.back(),
                    Icon { name: "chevron_left", size: 20 }
                }
            } else {
                div { style: "width:40px;flex:none" }
            }
            span { class: "topbar-title flex1", "{title}" }
            div { style: "width:40px;flex:none" }
        }
    }
}

#[component]
pub fn SectionHead(title: String, #[props(default)] hint: String) -> Element {
    rsx! {
        div { class: "section-head",
            span { class: "section-title", "{title}" }
            if !hint.is_empty() {
                span { class: "small muted", "{hint}" }
            }
        }
    }
}

#[component]
pub fn Notice(text: String, #[props(default)] tone: String) -> Element {
    let icon = if tone == "danger" || tone == "warn" { "alert" } else { "info" };
    let class = match tone.as_str() {
        "warn" => "notice notice--warn",
        "danger" => "notice notice--danger",
        _ => "notice",
    };
    rsx! {
        div { class: "{class}",
            span { style: "flex:none;margin-top:1px", Icon { name: icon, size: 16 } }
            span { "{text}" }
        }
    }
}

#[component]
pub fn EmptyState(icon: String, title: String, text: String) -> Element {
    rsx! {
        div { class: "empty",
            div { class: "success-burst", style: "width:54px;height:54px;margin-bottom:12px", Icon { name: icon, size: 24 } }
            div { class: "list-title", "{title}" }
            p { class: "small muted mt-4", "{text}" }
        }
    }
}

#[component]
pub fn Field(
    label: String,
    value: Signal<String>,
    #[props(default)] placeholder: String,
    #[props(default = "text".to_string())] kind: String,
    #[props(default)] error: Option<String>,
    #[props(default)] hint: Option<String>,
    #[props(default)] mono: bool,
    #[props(default)] secure: bool,
) -> Element {
    let mut reveal = use_signal(|| false);
    let show_plain = !secure || *reveal.peek();
    let input_type = if show_plain { kind.clone() } else { "password".to_string() };
    let current = value.read().clone();
    let class = if error.is_some() {
        "input input--error".to_string()
    } else if mono {
        "input input--mono".to_string()
    } else {
        "input".to_string()
    };
    let has_error = error.is_some();
    let error_text = error.clone().unwrap_or_default();
    let hint_text = hint.clone().unwrap_or_default();
    rsx! {
        div { class: "field",
            label { class: "field-label", "{label}" }
            div { class: "input-affix",
                input {
                    class: "{class}",
                    r#type: "{input_type}",
                    value: "{current}",
                    placeholder: "{placeholder}",
                    autocomplete: "off",
                    autocapitalize: "off",
                    spellcheck: "false",
                    oninput: move |e| value.set(e.value()),
                }
                if secure {
                    button {
                        class: "affix",
                        r#type: "button",
                        onclick: move |_| { let next = !*reveal.peek(); reveal.set(next); },
                        Icon { name: if show_plain { "eye_off" } else { "eye" }, size: 18 }
                    }
                }
            }
            if has_error {
                span { class: "field-error", "{error_text}" }
            }
            if !has_error && !hint_text.is_empty() {
                span { class: "field-hint", "{hint_text}" }
            }
        }
    }
}

#[component]
pub fn OtpInput(
    value: Signal<String>,
    #[props(default = 6)] len: usize,
    #[props(default)] error: Option<String>,
) -> Element {
    let current = value.read().clone();
    let class = if error.is_some() { "otp-input input--error" } else { "otp-input" };
    let has_error = error.is_some();
    let error_text = error.clone().unwrap_or_default();
    rsx! {
        div { class: "field",
            input {
                class: "{class}",
                inputmode: "numeric",
                autocomplete: "one-time-code",
                maxlength: "{len}",
                value: "{current}",
                placeholder: "••••••",
                oninput: move |e| {
                    let digits: String = e.value().chars().filter(|c| c.is_ascii_digit()).take(len).collect();
                    value.set(digits);
                },
            }
            if has_error {
                span { class: "field-error", "{error_text}" }
            }
        }
    }
}

#[component]
pub fn Toggle(label: String, value: Signal<bool>, #[props(default)] sub: String) -> Element {
    let on = value();
    rsx! {
        button {
            class: "row row--between",
            style: "width:100%;background:none;border:0;padding:13px 0;text-align:left",
            r#type: "button",
            onclick: move |_| { let next = !value(); value.set(next); },
            div { class: "col gap-4",
                span { class: "list-title", "{label}" }
                if !sub.is_empty() {
                    span { class: "list-sub", "{sub}" }
                }
            }
            div {
                style: if on {
                    "width:46px;height:27px;border-radius:999px;background:#00BE53;position:relative;transition:background .15s;flex:none"
                } else {
                    "width:46px;height:27px;border-radius:999px;background:#D2DFD6;position:relative;transition:background .15s;flex:none"
                },
                div {
                    style: if on {
                        "position:absolute;top:3px;left:22px;width:21px;height:21px;border-radius:50%;background:#fff;box-shadow:0 1px 3px rgba(0,0,0,.22);transition:left .15s"
                    } else {
                        "position:absolute;top:3px;left:3px;width:21px;height:21px;border-radius:50%;background:#fff;box-shadow:0 1px 3px rgba(0,0,0,.22);transition:left .15s"
                    }
                }
            }
        }
    }
}

#[component]
pub fn PinDots(
    #[props(default = 0)] count: usize,
    #[props(default = 4)] total: usize,
    #[props(default)] error: bool,
    #[props(default)] dark: bool,
) -> Element {
    let base = if dark { "pin-dots pin-dots--dark" } else { "pin-dots" };
    rsx! {
        div { class: "{base}",
            for index in 0..total {
                div {
                    class: if error && index < count {
                        "pin-dot pin-dot--error"
                    } else if index < count {
                        "pin-dot pin-dot--filled"
                    } else {
                        "pin-dot"
                    },
                }
            }
        }
    }
}

#[component]
pub fn PinPad(
    value: Signal<String>,
    error: Signal<Option<String>>,
    on_complete: EventHandler<String>,
    #[props(default)] dark: bool,
    #[props(default = 4)] max: usize,
) -> Element {
    fn press(
        mut value: Signal<String>,
        mut error: Signal<Option<String>>,
        on_complete: EventHandler<String>,
        max: usize,
        digit: char,
    ) {
        {
            let mut guard = value.write();
            if guard.len() < max {
                guard.push(digit);
            }
        }
        error.set(None);
        platform::tap();
        let entered = value.read().clone();
        if entered.chars().count() == max {
            on_complete.call(entered);
        }
    }

    fn erase(mut value: Signal<String>, mut error: Signal<Option<String>>) {
        value.write().pop();
        error.set(None);
        platform::tap();
    }
    let key_dark = if dark { "key key--dark" } else { "key" };
    let action_dark = if dark { "key key--muted key--dark" } else { "key key--muted" };
    rsx! {
        div { class: "keypad",
            for digit in ['1', '2', '3', '4', '5', '6', '7', '8', '9'] {
                button {
                    class: "{key_dark}",
                    r#type: "button",
                    onclick: move |_| press(value, error, on_complete, max, digit),
                    "{digit}"
                }
            }
            div {}
            button { class: "{key_dark}", r#type: "button", onclick: move |_| press(value, error, on_complete, max, '0'), "0" }
            button {
                class: "{action_dark}",
                r#type: "button",
                onclick: move |_| erase(value, error),
                Icon { name: "arrow_left", size: 19 }
            }
        }
    }
}

#[component]
pub fn CopyButton(
    text: String,
    #[props(default = "Copy".to_string())] label: String,
) -> Element {
    let mut store = use_context::<Store>();
    rsx! {
        button {
            class: "copy-pill",
            r#type: "button",
            onclick: move |_| {
                platform::copy(&text);
                platform::tap();
                store.notify(ToastKind::Success, "Copied");
            },
            Icon { name: "copy", size: 14 }
            span { "{label}" }
        }
    }
}

#[component]
pub fn QrView(data: String, #[props(default = 240)] size: u32) -> Element {
    let svg = kovapay_client::qr::address_qr_svg(&data, "#052A17", "#FFFFFF");
    rsx! {
        div { class: "qr-wrap", style: "max-width:{size}px;margin:0 auto",
            if let Some(svg) = svg {
                div { style: "width:100%", dangerous_inner_html: "{svg}" }
            } else {
                span { class: "small muted", "QR code unavailable" }
            }
        }
    }
}

#[component]
pub fn KeyValue(label: String, value: String) -> Element {
    rsx! {
        div { class: "kv",
            span { class: "kv-key", "{label}" }
            span { class: "kv-val", "{value}" }
        }
    }
}

#[component]
pub fn Sheet(title: String, on_close: EventHandler<()>, children: Element) -> Element {
    rsx! {
        div { class: "overlay", onclick: move |_| on_close.call(()),
            div { class: "sheet", onclick: move |e| e.stop_propagation(),
                div { class: "sheet-grab" }
                div { class: "row row--between",
                    span { class: "h3 flex1", "{title}" }
                    button { class: "icon-btn icon-btn--ghost", r#type: "button", onclick: move |_| on_close.call(()),
                        Icon { name: "close", size: 18 }
                    }
                }
                div { class: "mt-16", {children} }
            }
        }
    }
}

#[component]
pub fn ToastHost() -> Element {
    let mut store = use_context::<Store>();
    let toast = store.toast.read().clone();

    use_effect(move || {
        let current = store.toast.read().clone();
        if let Some(msg) = current {
            spawn(async move {
                let mut timer = document::eval("setTimeout(() => dioxus.send(1), 3400);");
                let _ = timer.recv::<i64>().await;
                let still_same = store
                    .toast
                    .read()
                    .as_ref()
                    .map(|m| m.text == msg.text)
                    .unwrap_or(false);
                if still_same {
                    store.toast.set(None);
                }
            });
        }
    });

    let Some(msg) = toast else { return rsx! {} };
    let class = match msg.kind {
        ToastKind::Error => "toast toast--error",
        ToastKind::Success => "toast toast--success",
        ToastKind::Info => "toast",
    };
    let icon = match msg.kind {
        ToastKind::Error => "alert",
        ToastKind::Success => "check",
        ToastKind::Info => "info",
    };
    rsx! {
        div { class: "{class}",
            span { style: "flex:none;margin-top:1px", Icon { name: icon, size: 17 } }
            span { class: "flex1", "{msg.text}" }
        }
    }
}

#[component]
pub fn Loading(#[props(default = "Loading".to_string())] text: String) -> Element {
    rsx! {
        div { class: "col gap-8", style: "padding:20px 0",
            p { class: "tiny muted center", "{text}" }
            div { class: "skeleton", style: "height:13px;width:58%" }
            div { class: "skeleton", style: "height:13px;width:82%" }
            div { class: "skeleton", style: "height:13px;width:44%" }
        }
    }
}

#[component]
fn TabButton(label: &'static str, icon: &'static str, route: Route, active: bool) -> Element {
    let mut store = use_context::<Store>();
    rsx! {
        button {
            class: if active { "tab tab--active" } else { "tab" },
            r#type: "button",
            onclick: move |_| {
                platform::tap();
                store.go(route.clone());
            },
            span { class: "tab-ic", Icon { name: icon, size: 22 } }
            span { "{label}" }
            span { class: "tab-dot" }
        }
    }
}

#[component]
pub fn TabBar() -> Element {
    let mut store = use_context::<Store>();
    let current = store.route.read().clone();
    rsx! {
        nav { class: "tabbar",
            TabButton { label: "Home", icon: "home", route: Route::Home, active: current == Route::Home }
            TabButton { label: "Activity", icon: "activity", route: Route::Activity, active: current == Route::Activity }
            TabButton { label: "Wallets", icon: "wallet", route: Route::Wallets, active: current == Route::Wallets }
            TabButton { label: "Profile", icon: "user", route: Route::Profile, active: current == Route::Profile }
        }
    }
}

/// Formats a transaction amount using its own currency, so crypto never renders
/// with a naira symbol.
pub fn tx_amount(value: &str, currency: &str) -> String {
    if currency.is_empty() || currency.eq_ignore_ascii_case("NGN") {
        naira(value)
    } else {
        format!("{} {}", crypto_amount(value), currency.to_ascii_uppercase())
    }
}

#[component]
pub fn TransactionRow(tx: Transaction) -> Element {
    let credit = tx.is_credit();
    let amount = tx_amount(&tx.amount, &tx.currency);
    let signed = if credit { format!("+{amount}") } else { format!("-{amount}") };
    let when = tx
        .occurred_at
        .as_deref()
        .map(relative_time)
        .filter(|s| !s.is_empty())
        .unwrap_or_default();
    let status = tx.status.to_ascii_lowercase();
    let subtitle = if status.is_empty() || status == "successful" || status == "completed" {
        when
    } else {
        format!("{when} · {status}")
    };
    rsx! {
        div { class: "list-row",
            if let Some(asset) = tx.asset.clone() {
                div { class: "asset-tile asset-tile--sm", AssetGlyph { symbol: asset, size: 34 } }
            } else {
                div {
                    class: "asset-tile asset-tile--sm",
                    style: "background:rgba(0,208,90,.12);color:#0A6A3A;border:1px solid rgba(0,208,90,.18);",
                    Icon { name: if credit { "receive" } else { "send" }, size: 18 }
                }
            }
            div { class: "col flex1",
                span { class: "list-title", "{tx.title()}" }
                if !subtitle.is_empty() {
                    span { class: "list-sub", "{subtitle}" }
                }
            }
            span { class: if credit { "amount-pos small" } else { "amount-neg small" }, "{signed}" }
        }
    }
}

/// Primary "money in / money out" action row used on the dashboard.
#[component]
pub fn QuickAction(icon: &'static str, label: &'static str, on_click: EventHandler<()>) -> Element {
    rsx! {
        button {
            class: "tile",
            r#type: "button",
            onclick: move |_| on_click.call(()),
            Icon { name: icon, size: 21 }
            span { "{label}" }
        }
    }
}
