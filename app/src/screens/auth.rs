//! Sign-up, email verification, sign-in, password reset and the PIN screens.

use dioxus::prelude::*;
use kovapay_client::api::DeviceInfo;
use kovapay_client::validation;

use crate::components::{AppBar, Field, Notice, OtpInput, PinDots, PinPad};
use crate::flows;
use crate::icons::{Icon, Wordmark};
use crate::platform;
use crate::store::{Route, Store, ToastKind};

#[component]
pub fn Welcome() -> Element {
    let mut store = use_context::<Store>();
    let logo = asset!("/assets/logo_kovapay.png");
    rsx! {
        div { class: "welcome",
            div { class: "row", style: "gap:10px;align-items:center",
                img { src: "{logo}", alt: "KovaPay", style: "height:38px;width:auto;display:block;object-fit:contain" }
            }
            div { class: "welcome-hero",
                h1 { class: "welcome-headline", "Crypto arrives. " em { "Naira lands." } }
                p { class: "welcome-sub",
                    "One account for your on-chain balances and your naira ledger. Receive crypto, settle in naira, pay out to any Nigerian bank."
                }
                div { class: "trust-row",
                    div { class: "trust-item", Icon { name: "shield", size: 15 } span { "Identity verified" } }
                    div { class: "trust-item", Icon { name: "bank", size: 15 } span { "Naira payouts" } }
                    div { class: "trust-item", Icon { name: "lock", size: 15 } span { "PIN protected" } }
                }
            }
            div { class: "col gap-10",
                button {
                    class: "btn btn--primary",
                    r#type: "button",
                    onclick: move |_| store.go(Route::Register),
                    "Create your account"
                }
                button {
                    class: "btn btn--dark",
                    r#type: "button",
                    onclick: move |_| store.go(Route::Login),
                    "I already have an account"
                }
            }
            p { class: "tiny center mt-16", style: "color:rgba(226,244,232,.42)", "KovaPay · kovapay.online" }
        }
    }
}

#[component]
pub fn Register() -> Element {
    let mut store = use_context::<Store>();
    let mut full_name = use_signal(String::new);
    let mut email = use_signal(|| store.prefs.read().last_email.clone());
    let mut phone = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let password_value = password.read().clone();
    let email_value = email.read().clone();
    let rules = validation::password_rules(&password_value, &email_value);
    let rule_rows: Vec<(String, bool)> = rules
        .into_iter()
        .map(|rule| (rule.label.to_string(), rule.met))
        .collect();
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();

    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let name = full_name.read().trim().to_string();
        let mail = email.read().trim().to_lowercase();
        let pass = password.read().clone();
        let phone_value = phone.read().trim().to_string();
        if name.split_whitespace().count() < 2 {
            error.set(Some("Enter your first and last name.".into()));
            return;
        }
        if !validation::email_valid(&mail) {
            error.set(Some("Enter a valid email address.".into()));
            return;
        }
        if !validation::password_valid(&pass, &mail) {
            error.set(Some("Your password does not meet the requirements yet.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            let phone_number = if phone_value.is_empty() { None } else { Some(phone_value) };
            match store
                .api
                .register(&name, &mail, &pass, phone_number, store.device())
                .await
            {
                Ok(response) => {
                    busy.set(false);
                    store.prefs.with_mut(|p| p.last_email = mail.clone());
                    store.save_prefs();
                    store.go(Route::VerifyEmail { email: mail, debug_code: response.debug_code });
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    rsx! {
        div { class: "screen screen--dark auth-screen",
            AppBar { title: "Create account".to_string(), back: true, dark: true }
            h2 { class: "h2", "Open your KovaPay account" }
            p { class: "small muted mt-8", "It takes about two minutes. You can add wallets and naira accounts right after." }

            div { class: "stack mt-24",
                Field {
                    label: "Full name".to_string(),
                    value: full_name,
                    placeholder: "Full Name".to_string(),
                }
                Field {
                    label: "Email".to_string(),
                    value: email,
                    placeholder: "you@example.com".to_string(),
                    kind: "email".to_string(),
                }
                Field {
                    label: "Phone number (optional)".to_string(),
                    value: phone,
                    placeholder: "+234 801 234 5678".to_string(),
                    kind: "tel".to_string(),
                }
                Field {
                    label: "Password".to_string(),
                    value: password,
                    placeholder: "At least 8 characters".to_string(),
                    secure: true,
                }
            }

            div { class: "card card--tight mt-12",
                for (label, met) in rule_rows {
                    div { class: "row gap-8", style: "padding:4px 0",
                        span {
                            style: if met { "color:#00BE53;display:flex" } else { "color:#B9C6BD;display:flex" },
                            Icon { name: "check", size: 14 }
                        }
                        span { class: if met { "tiny" } else { "tiny muted" }, "{label}" }
                    }
                }
            }

            if !err.is_empty() {
                div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
            }

            div { class: "mt-auto" }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                disabled: loading,
                onclick: submit,
                if loading { "Creating account…" } else { "Continue" }
            }
            p { class: "tiny center mt-12", style: "color:rgba(226,244,232,.55)",
                "By continuing you agree to KovaPay's terms and privacy policy."
            }
            button {
                class: "text-btn mt-16",
                r#type: "button",
                onclick: move |_| store.go(Route::Login),
                "Already registered? Sign in"
            }
        }
    }
}

#[component]
pub fn VerifyEmail() -> Element {
    let mut store = use_context::<Store>();
    let route = store.route.read().clone();
    let Route::VerifyEmail { email, debug_code } = route else {
        return rsx! {};
    };
    let mut code = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut resending = use_signal(|| false);
    let mut hint = use_signal(|| debug_code.clone());

    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let resend_busy = *resending.read();
    let demo = hint.read().clone().unwrap_or_default();

    let email_for_verify = email.clone();
    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let entered = code.read().clone();
        if entered.chars().count() != 6 {
            error.set(Some("Enter the 6-digit code from your email.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        let mail = email_for_verify.clone();
        spawn(async move {
            let device = store.device();
            match store.api.verify_email(&mail, &entered, device).await {
                Ok(bundle) => {
                    busy.set(false);
                    store.store_session();
                    store.prefs.with_mut(|p| p.last_email = mail.clone());
                    store.save_prefs();
                    let pin_set = bundle.profile.pin_set;
                    store.profile.set(Some(bundle.profile));
                    if pin_set {
                        store.reset_to(Route::Unlock);
                    } else {
                        store.reset_to(Route::SetupPin { change: false });
                    }
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    let email_for_resend = email.clone();
    let resend = move |_| {
        if *resending.peek() {
            return;
        }
        let mail = email_for_resend.clone();
        resending.set(true);
        spawn(async move {
            match store.api.resend_otp(&mail, "signup").await {
                Ok(issued) => {
                    resending.set(false);
                    if let Some(debug) = issued.debug_code {
                        hint.set(Some(debug));
                        store.notify(ToastKind::Info, "Sandbox code filled in for you.");
                    } else {
                        store.notify(ToastKind::Success, "A new code is on its way.");
                    }
                }
                Err(error_value) => {
                    resending.set(false);
                    store.notify(ToastKind::Error, error_value.message());
                }
            }
        });
    };

    rsx! {
        div { class: "screen screen--dark auth-screen",
            AppBar { title: "Verify email".to_string(), back: true, dark: true }
            h2 { class: "h2", "Check your inbox" }
            p { class: "small muted mt-8",
                "We sent a 6-digit code to " strong { "{email}" } ". It expires in 15 minutes."
            }
            if !demo.is_empty() {
                div { class: "mt-16", Notice { tone: "warn".to_string(), text: format!("Sandbox code: {demo}") } }
            }
            div { class: "mt-24",
                OtpInput { value: code, error: if err.is_empty() { None } else { Some(err.clone()) } }
            }
            if err.is_empty() {
                p { class: "field-hint mt-8", "Tap the code to paste it from your email." }
            }
            div { class: "mt-auto" }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                disabled: loading,
                onclick: submit,
                if loading { "Verifying…" } else { "Verify and continue" }
            }
            button {
                class: "text-btn mt-16",
                r#type: "button",
                disabled: resend_busy,
                onclick: resend,
                if resend_busy { "Sending…" } else { "Resend code" }
            }
        }
    }
}

#[component]
pub fn Login() -> Element {
    let mut store = use_context::<Store>();
    let mut email = use_signal(|| store.prefs.read().last_email.clone());
    let mut password = use_signal(String::new);
    let mut code = use_signal(String::new);
    let mut needs_code = use_signal(|| false);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let approvals = *needs_code.read();

    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let mail = email.read().trim().to_lowercase();
        let pass = password.read().clone();
        let entered = code.read().trim().to_string();
        if !validation::email_valid(&mail) {
            error.set(Some("Enter a valid email address.".into()));
            return;
        }
        if pass.is_empty() {
            error.set(Some("Enter your password.".into()));
            return;
        }
        if *needs_code.peek() && entered.chars().count() != 6 {
            error.set(Some("Enter the 6-digit code from your email.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        let device = store.device();
        spawn(async move {
            let submitted = if entered.is_empty() { None } else { Some(entered.as_str()) };
            match store.api.login(&mail, &pass, device, submitted).await {
                Ok(bundle) => {
                    busy.set(false);
                    store.store_session();
                    store.prefs.with_mut(|p| p.last_email = mail.clone());
                    store.save_prefs();
                    let pin_set = bundle.profile.pin_set;
                    store.profile.set(Some(bundle.profile));
                    store.unlocked.set(false);
                    store.load_dashboard();
                    if pin_set {
                        store.reset_to(Route::Unlock);
                    } else {
                        store.reset_to(Route::SetupPin { change: false });
                    }
                }
                Err(error_value) => {
                    busy.set(false);
                    if error_value.code() == Some("email_unverified") {
                        store.go(Route::VerifyEmail { email: mail, debug_code: None });
                        return;
                    }
                    if error_value.code() == Some("new_device_blocked") {
                        needs_code.set(true);
                        code.set(String::new());
                    }
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    let resend = move |_| {
        let mail = email.read().trim().to_lowercase();
        if !validation::email_valid(&mail) {
            error.set(Some("Enter a valid email address.".into()));
            return;
        }
        spawn(async move {
            match store.api.resend_otp(&mail, "device").await {
                Ok(_) => store.notify(ToastKind::Success, "A new approval code is on its way."),
                Err(error_value) => error.set(Some(error_value.message())),
            }
        });
    };

    rsx! {
        div { class: "screen screen--dark auth-screen",
            AppBar { title: "Sign in".to_string(), back: true, dark: true }
            h2 { class: "h2", "Welcome back" }
            p { class: "small muted mt-8", "Sign in to your ledger, wallets and payouts." }
            div { class: "stack mt-24",
                Field {
                    label: "Email".to_string(),
                    value: email,
                    placeholder: "you@example.com".to_string(),
                    kind: "email".to_string(),
                }
                Field {
                    label: "Password".to_string(),
                    value: password,
                    placeholder: "Your password".to_string(),
                    secure: true,
                }
            }
            if approvals {
                div { class: "card card--tight mt-16",
                    p { class: "small muted",
                        "A different device is signed in to this account. For your safety we blocked this sign-in and emailed you a 6-digit approval code."
                    }
                    div { class: "mt-12",
                        OtpInput { value: code }
                    }
                    div { class: "row row--between mt-8",
                        span { class: "field-hint", "Enter the code to allow this device." }
                        button {
                            class: "text-btn",
                            r#type: "button",
                            onclick: resend,
                            "Resend code"
                        }
                    }
                }
            }
            if !err.is_empty() {
                div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
            }
            div { class: "mt-auto" }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                disabled: loading,
                onclick: submit,
                if loading {
                    "Signing in…"
                } else if approvals {
                    "Approve this device"
                } else {
                    "Sign in"
                }
            }
            if !approvals {
                div { class: "row row--between mt-16",
                    button {
                        class: "text-btn",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Forgot { email: store.prefs.read().last_email.clone() }),
                        "Forgot password?"
                    }
                    button {
                        class: "text-btn",
                        r#type: "button",
                        onclick: move |_| store.go(Route::Register),
                        "Create an account"
                    }
                }
            } else {
                button {
                    class: "text-btn mt-16",
                    r#type: "button",
                    onclick: move |_| {
                        needs_code.set(false);
                        code.set(String::new());
                        error.set(None);
                    },
                    "Cancel"
                }
            }
        }
    }
}

#[component]
pub fn Forgot() -> Element {
    let mut store = use_context::<Store>();
    let route = store.route.read().clone();
    let Route::Forgot { email: initial } = route else {
        return rsx! {};
    };
    let mut email = use_signal(|| initial);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();

    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let mail = email.read().trim().to_lowercase();
        if !validation::email_valid(&mail) {
            error.set(Some("Enter a valid email address.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match store.api.forgot_password(&mail).await {
                Ok(issued) => {
                    busy.set(false);
                    store.go(Route::ResetPassword { email: mail, debug_code: issued.debug_code });
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    rsx! {
        div { class: "screen screen--dark auth-screen",
            AppBar { title: "Reset password".to_string(), back: true, dark: true }
            h2 { class: "h2", "Let's get you back in" }
            p { class: "small muted mt-8",
                "Enter the email on your account and we'll send a 6-digit reset code."
            }
            div { class: "mt-24",
                Field {
                    label: "Email".to_string(),
                    value: email,
                    placeholder: "you@example.com".to_string(),
                    kind: "email".to_string(),
                }
            }
            if !err.is_empty() {
                div { class: "mt-12", Notice { text: err.clone(), tone: "danger".to_string() } }
            }
            div { class: "mt-auto" }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                disabled: loading,
                onclick: submit,
                if loading { "Sending code…" } else { "Send reset code" }
            }
        }
    }
}

#[component]
pub fn ResetPassword() -> Element {
    let mut store = use_context::<Store>();
    let route = store.route.read().clone();
    let Route::ResetPassword { email, debug_code } = route else {
        return rsx! {};
    };
    let mut code = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut hint = use_signal(|| debug_code.clone());

    let err = error.read().clone().unwrap_or_default();
    let loading = *busy.read();
    let demo = hint.read().clone().unwrap_or_default();
    let password_value = password.read().clone();
    let rules: Vec<(String, bool)> = validation::password_rules(&password_value, &email)
        .into_iter()
        .map(|rule| (rule.label.to_string(), rule.met))
        .collect();

    let email_for_submit = email.clone();
    let submit = move |_| {
        if *busy.peek() {
            return;
        }
        let entered = code.read().clone();
        let pass = password.read().clone();
        if entered.chars().count() != 6 {
            error.set(Some("Enter the 6-digit code from your email.".into()));
            return;
        }
        if !validation::password_valid(&pass, &email_for_submit) {
            error.set(Some("Your new password does not meet the requirements yet.".into()));
            return;
        }
        error.set(None);
        busy.set(true);
        let mail = email_for_submit.clone();
        spawn(async move {
            match store.api.reset_password(&mail, &entered, &pass).await {
                Ok(()) => {
                    busy.set(false);
                    store.notify(ToastKind::Success, "Password updated. Sign in with your new password.");
                    store.reset_to(Route::Login);
                }
                Err(error_value) => {
                    busy.set(false);
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    rsx! {
        div { class: "screen screen--dark auth-screen",
            AppBar { title: "New password".to_string(), back: true, dark: true }
            h2 { class: "h2", "Set a new password" }
            p { class: "small muted mt-8", "We sent a reset code to {email}." }
            if !demo.is_empty() {
                div { class: "mt-16", Notice { tone: "warn".to_string(), text: format!("Sandbox code: {demo}") } }
            }
            div { class: "mt-24",
                OtpInput { value: code, error: if err.is_empty() { None } else { Some(err.clone()) } }
            }
            div { class: "mt-16",
                Field {
                    label: "New password".to_string(),
                    value: password,
                    placeholder: "At least 8 characters".to_string(),
                    secure: true,
                }
            }
            div { class: "card card--tight mt-12",
                for (label, met) in rules {
                    div { class: "row gap-8", style: "padding:4px 0",
                        span {
                            style: if met { "color:#00BE53;display:flex" } else { "color:#B9C6BD;display:flex" },
                            Icon { name: "check", size: 14 }
                        }
                        span { class: if met { "tiny" } else { "tiny muted" }, "{label}" }
                    }
                }
            }
            div { class: "mt-auto" }
            button {
                class: "btn btn--primary mt-20",
                r#type: "button",
                disabled: loading,
                onclick: submit,
                if loading { "Updating…" } else { "Update password" }
            }
        }
    }
}

#[component]
pub fn SetupPin() -> Element {
    let mut store = use_context::<Store>();
    let route = store.route.read().clone();
    let changing = matches!(route, Route::SetupPin { change: true });
    let mut stage = use_signal(|| 0u8);
    let mut first = use_signal(String::new);
    let mut entry = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let err = error.read().clone().unwrap_or_default();
    let current_stage = *stage.read();
    let dots = entry.read().chars().count();
    let loading = *busy.read();

    let complete = move |pin: String| {
        if current_stage == 0 {
            first.set(pin);
            entry.set(String::new());
            stage.set(1);
            return;
        }
        if pin != *first.read() {
            error.set(Some("Those PINs didn't match. Try again.".into()));
            entry.set(String::new());
            first.set(String::new());
            stage.set(0);
            return;
        }
        error.set(None);
        busy.set(true);
        spawn(async move {
            match store.api.set_pin(&pin, None).await {
                Ok(()) => {
                    busy.set(false);
                    store.clear_pin();
                    store.profile.with_mut(|profile| {
                        if let Some(profile) = profile {
                            profile.pin_set = true;
                        }
                    });
                    store.unlocked.set(true);
                    if changing {
                        store.notify(ToastKind::Success, "PIN updated");
                        store.back();
                    } else {
                        let verified = store
                            .profile
                            .read()
                            .as_ref()
                            .map(|p| p.is_kyc_verified())
                            .unwrap_or(false);
                        store.notify(ToastKind::Success, "PIN set. Keep it private.");
                        if verified {
                            store.reset_to(Route::Home);
                            store.load_dashboard();
                        } else {
                            store.reset_to(Route::Kyc);
                        }
                    }
                }
                Err(error_value) => {
                    busy.set(false);
                    entry.set(String::new());
                    error.set(Some(error_value.message()));
                }
            }
        });
    };

    let title = if changing { "Change your PIN" } else { "Create your PIN" };
    let headline = if current_stage == 0 { "Choose a 4-digit PIN" } else { "Confirm your PIN" };
    let caption = if current_stage == 0 {
        "You'll use this PIN to sign in and to approve every payment."
    } else {
        "Enter the same PIN once more."
    };

    rsx! {
        div { class: "screen screen--dark auth-screen",
            if changing {
                AppBar { title: title.to_string(), back: true, dark: true }
            }
            div { class: "col gap-8 center mt-16",
                div { class: "success-burst", Icon { name: "lock", size: 30 } }
                h2 { class: "h2", "{headline}" }
                p { class: "small muted", "{caption}" }
            }
            div { class: "mt-24",
                PinDots { count: dots, error: !err.is_empty() }
            }
            if !err.is_empty() {
                p { class: "field-error center mt-8", "{err}" }
            }
            div { class: "mt-20",
                PinPad { value: entry, error: error, dark: true, on_complete: complete }
            }
            if loading {
                p { class: "tiny muted center mt-12", "Saving your PIN…" }
            }
            div { class: "mt-auto" }
            p { class: "tiny muted center mt-16",
                "Avoid birthdays, repeated digits or 1234. KovaPay will never ask you to share this PIN."
            }
        }
    }
}

#[component]
pub fn Unlock() -> Element {
    let mut store = use_context::<Store>();
    let entry = store.pin_entry;
    let error = store.pin_error;
    let dots = entry.read().chars().count();
    let has_error = error.read().is_some();
    let err = error.read().clone().unwrap_or_default();
    let busy = *store.pin_busy.read();
    let name = store
        .profile
        .read()
        .as_ref()
        .map(|p| p.first_name())
        .unwrap_or_else(|| "there".into());

    let logo = asset!("/assets/logo_kovapay.png");
    rsx! {
        div { class: "screen screen--dark",
            div { class: "col center", style: "margin-top:40px",
                img { src: "{logo}", alt: "KovaPay", style: "height:42px;width:auto;display:block;object-fit:contain;margin:0 auto" }
            }
            div { class: "col gap-8 center", style: "margin-top:36px",
                div { class: "avatar avatar--dark", style: "width:52px;height:52px;font-size:16px",
                    {store.profile.read().as_ref().map(|p| p.initials()).unwrap_or_else(|| "K".into())}
                }
                h2 { class: "h2", style: "color:#F2F7F3", "Hello, {name}" }
                p { class: "small", style: "color:rgba(226,244,232,.6)", "Enter your PIN to unlock KovaPay" }
            }
            div { class: "mt-24",
                PinDots { count: dots, error: has_error, dark: true }
            }
            if !err.is_empty() {
                p { class: "center mt-8", style: "color:#FF9B92;font-size:12.5px", "{err}" }
            }
            div { class: "mt-20",
                PinPad {
                    value: entry,
                    error: error,
                    dark: true,
                    on_complete: move |pin| flows::unlock(store, pin),
                }
            }
            if busy {
                p { class: "tiny center mt-12", style: "color:rgba(226,244,232,.5)", "Checking…" }
            }
            div { class: "mt-auto" }
        }
    }
}
