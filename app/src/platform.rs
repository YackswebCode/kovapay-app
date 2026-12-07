use dioxus::prelude::*;

/// Copies text through the WebView clipboard API. Silently no-ops if the
/// platform denies clipboard access.
pub fn copy(text: &str) {
    let payload = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());
    let script = format!(
        "try {{ navigator.clipboard.writeText({payload}); }} catch (e) {{}}"
    );
    let _ = document::eval(&script);
}

/// Short haptic tick on supported Android WebViews; ignored elsewhere.
pub fn tap() {
    let _ = document::eval("try { navigator.vibrate && navigator.vibrate(6); } catch (e) {}");
}

pub fn success_tick() {
    let _ = document::eval("try { navigator.vibrate && navigator.vibrate([10, 40, 18]); } catch (e) {}");
}

/// Reads the platform push token if the Android host has exposed one. The host
/// may inject `window.__kovaPushToken` from Firebase; without it the app falls
/// back to refresh-on-open and the server still delivers to any registered
/// device token.
pub fn push_token() -> Option<String> {
    let script = r#"
        if (window.__kovaPushToken) { dioxus.send(window.__kovaPushToken); }
        else { dioxus.send(null); }
    "#;
    let mut eval = document::eval(script);
    spawn(async move {
        if let Ok(Some(token)) = eval.recv::<Option<String>>().await {
            if token.len() > 10 {
                if let Some(store) = try_consume_context::<crate::store::Store>() {
                    let api = store.api.clone();
                    spawn(async move {
                        let _ = api.register_device(&token, "android", "1.0.0").await;
                    });
                }
            }
        }
    });
    None
}
