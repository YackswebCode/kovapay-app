//! KovaPay for Android — a Rust + Dioxus client for a KovaPay account.
//!
//! The app is deliberately thin on secrets: it talks to the KovaPay mobile
//! backend, which holds the API key, encrypts it at rest and proxies calls.

mod components;
mod flows;
mod icons;
mod platform;
mod scan;
mod screens;
mod store;
mod theme;

use dioxus::prelude::*;

use components::{PinDots, PinPad, TabBar, ToastHost};
use icons::Icon;
use store::{Route, Store};

fn main() {
    dioxus::launch(App);
}

const VIEWPORT_JS: &str = r#"
(function () {
  var head = document.head || document.getElementsByTagName('head')[0];
  var viewport = document.querySelector('meta[name="viewport"]');
  if (!viewport) {
    viewport = document.createElement('meta');
    viewport.setAttribute('name', 'viewport');
    head.appendChild(viewport);
  }
  viewport.setAttribute('content', 'width=device-width, initial-scale=1, maximum-scale=1, viewport-fit=cover');
  var theme = document.querySelector('meta[name="theme-color"]');
  if (!theme) {
    theme = document.createElement('meta');
    theme.setAttribute('name', 'theme-color');
    head.appendChild(theme);
  }
  theme.setAttribute('content', '#F4F8F5');
  document.documentElement.style.background = '#F4F8F5';
})();
"#;

#[component]
fn App() -> Element {
    let store = use_context_provider(Store::new);
    let mut splash_done = use_signal(|| false);

    use_effect(move || {
        let _ = document::eval(VIEWPORT_JS);
    });

    use_effect(move || {
        store.boot();
    });

    // Bridge the WebView history to the in-app route stack so the Android back
    // key (and any popstate) returns to the previous screen instead of exiting.
    use_effect(move || {
        spawn(async move {
            let mut eval = document::eval(
                r#"
                window.__kovaDepth = window.__kovaDepth || 0;
                window.__kovaPop = function () {
                  dioxus.send('back');
                };
                window.addEventListener('popstate', function () {
                  window.__kovaDepth = Math.max(0, (window.__kovaDepth || 0) - 1);
                  dioxus.send('back');
                });
                "#,
            );
            loop {
                match eval.recv::<String>().await {
                    Ok(_) => store.pop_route(),
                    Err(_) => break,
                }
            }
        });
    });

    use_effect(move || {
        spawn(async move {
            let mut timer = document::eval("setTimeout(() => dioxus.send(1), 1400);");
            let _ = timer.recv::<i64>().await;
            splash_done.set(true);
        });
    });

    let route = store.route.read().clone();
    let show_tabs = route.is_tab();
    let sheet_open = store.pending.read().is_some();
    let show_splash = !*splash_done.read();

    rsx! {
        style { dangerous_inner_html: "{theme::THEME_CSS}" }
        div { class: "app",
            {screen(&route)}
            if show_tabs {
                TabBar {}
            }
            if sheet_open {
                PinSheet {}
            }
            if show_splash {
                SplashScreen {}
            }
            ToastHost {}
        }
    }
}

fn screen(route: &Route) -> Element {
    match route {
        Route::Welcome => rsx! { screens::auth::Welcome {} },
        Route::Register => rsx! { screens::auth::Register {} },
        Route::VerifyEmail { .. } => rsx! { screens::auth::VerifyEmail {} },
        Route::Login => rsx! { screens::auth::Login {} },
        Route::Forgot { .. } => rsx! { screens::auth::Forgot {} },
        Route::ResetPassword { .. } => rsx! { screens::auth::ResetPassword {} },
        Route::SetupPin { .. } => rsx! { screens::auth::SetupPin {} },
        Route::Unlock => rsx! { screens::auth::Unlock {} },
        Route::Kyc => rsx! { screens::kyc::Kyc {} },
        Route::Home => rsx! { screens::home::Home {} },
        Route::Activity => rsx! { screens::home::Activity {} },
        Route::Notifications => rsx! { screens::notifications::Notifications {} },
        Route::Wallets => rsx! { screens::wallets::Wallets {} },
        Route::WalletDetail { .. } => rsx! { screens::wallets::WalletDetail {} },
        Route::CreateWallet => rsx! { screens::wallets::CreateWallet {} },
        Route::Send => rsx! { screens::send::Send {} },
        Route::SendSuccess => rsx! { screens::send::SendSuccess {} },
        Route::Receive => rsx! { screens::receive::Receive {} },
        Route::Withdraw => rsx! { screens::withdraw::Withdraw {} },
        Route::WithdrawSuccess => rsx! { screens::withdraw::WithdrawSuccess {} },
        Route::Profile => rsx! { screens::profile::Profile {} },
        Route::Security => rsx! { screens::profile::Security {} },
        Route::CloseAccount => rsx! { screens::profile::CloseAccount {} },
    }
}

#[component]
fn SplashScreen() -> Element {
    // The artwork already carries the wordmark and coin set, so the screen shows it
    // whole (contain) on the same near-black background instead of cropping it.
    let splash = asset!("/assets/splash.png");
    rsx! {
        div { class: "splash",
            img { class: "splash-image", src: "{splash}", alt: "KovaPay" }
        }
    }
}


#[component]
fn PinSheet() -> Element {
    let mut store = use_context::<Store>();
    let Some(action) = store.pending.read().clone() else {
        return rsx! {};
    };
    let dots = store.pin_entry.read().chars().count();
    let error = store.pin_error.read().clone();
    let has_error = error.is_some();
    let message = error.unwrap_or_default();
    let busy = *store.pin_busy.read();

    let close = move |_| {
        if *store.pin_busy.peek() {
            return;
        }
        store.pending.set(None);
        store.clear_pin();
    };

    rsx! {
        div { class: "overlay",
            div { class: "sheet",
                div { class: "sheet-grab" }
                div { class: "row row--between",
                    div { class: "col gap-4",
                        span { class: "eyebrow", "Authorise with PIN" }
                        span { class: "h3", "{action.headline()}" }
                    }
                    button {
                        class: "icon-btn icon-btn--ghost",
                        r#type: "button",
                        onclick: close,
                        Icon { name: "close", size: 18 }
                    }
                }
                p { class: "small muted mt-8", "{action.detail()}" }
                div { class: "mt-16",
                    PinDots { count: dots, error: has_error }
                }
                if !message.is_empty() {
                    p { class: "field-error center", "{message}" }
                }
                div { class: "mt-12",
                    PinPad {
                        value: store.pin_entry,
                        error: store.pin_error,
                        on_complete: move |pin| flows::confirm(store, pin),
                    }
                }
                if busy {
                    p { class: "tiny muted center mt-8", "Authorising…" }
                }
            }
        }
    }
}
