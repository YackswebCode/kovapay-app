//! QR scanning.
//!
//! The Android WebView exposes `getUserMedia` and (on modern builds)
//! `BarcodeDetector`, so scanning runs inside the webview without extra
//! permissions in Rust. When the camera or detector is unavailable — an
//! insecure origin or an older WebView — the sheet falls back to pasting the
//! address, which always works.

use dioxus::prelude::*;

use crate::components::Field;
use crate::icons::Icon;
use crate::platform;
use crate::store::{Store, ToastKind};

const SCANNER_JS: &str = r#"
(async () => {
  const video = document.getElementById('kova-scan-video');
  if (!video) { dioxus.send(JSON.stringify({ error: 'The camera view is not ready.' })); return; }
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    dioxus.send(JSON.stringify({ error: 'This device cannot open the camera from the app.' })); return;
  }
  if (!('BarcodeDetector' in window)) {
    dioxus.send(JSON.stringify({ error: 'QR detection is not available on this device.' })); return;
  }
  let stream;
  try {
    stream = await navigator.mediaDevices.getUserMedia({ video: { facingMode: 'environment' }, audio: false });
  } catch (e) {
    const msg = (e && e.name === 'NotAllowedError')
      ? 'Camera permission was denied. Allow camera for KovaPay in Android settings, then try again.'
      : 'Camera could not be opened. You can paste the address below.';
    dioxus.send(JSON.stringify({ error: msg })); return;
  }
  window.__kovaScanStream = stream;
  video.srcObject = stream;
  try { await video.play(); } catch (e) {}
  const detector = new BarcodeDetector({ formats: ['qr_code'] });
  const stop = () => { try { stream.getTracks().forEach(t => t.stop()); } catch (e) {} };
  const tick = async () => {
    if (!video || video.readyState < 2) { setTimeout(tick, 250); return; }
    try {
      const codes = await detector.detect(video);
      if (codes && codes.length) { stop(); dioxus.send(JSON.stringify({ text: codes[0].rawValue })); return; }
    } catch (e) {}
    setTimeout(tick, 320);
  };
  tick();
})();
"#;

const STOP_JS: &str = r#"
try { if (window.__kovaScanStream) { window.__kovaScanStream.getTracks().forEach(t => t.stop()); window.__kovaScanStream = null; } } catch (e) {}
"#;

#[component]
pub fn ScanSheet(on_close: EventHandler<()>, on_scan: EventHandler<String>) -> Element {
    let mut store = use_context::<Store>();
    let mut manual = use_signal(String::new);
    let mut status = use_signal(|| Some("Point the camera at a wallet QR code.".to_string()));
    let mut scanning = use_signal(|| false);

    use_drop(move || {
        let _ = document::eval(STOP_JS);
    });

    let start = move |_| {
        if *scanning.peek() {
            return;
        }
        scanning.set(true);
        status.set(Some("Starting camera…".into()));
        spawn(async move {
            let mut eval = document::eval(SCANNER_JS);
            match eval.recv::<String>().await {
                Ok(payload) => {
                    #[derive(serde::Deserialize)]
                    struct Event {
                        #[serde(default)]
                        text: Option<String>,
                        #[serde(default)]
                        error: Option<String>,
                    }
                    match serde_json::from_str::<Event>(&payload) {
                        Ok(Event { text: Some(text), .. }) if !text.trim().is_empty() => {
                            platform::success_tick();
                            on_scan.call(text);
                        }
                        Ok(Event { error: Some(message), .. }) => status.set(Some(message)),
                        _ => status.set(Some("No QR code found. Try again or paste the address.".into())),
                    }
                }
                Err(_) => status.set(Some("Scanning stopped.".into())),
            }
            scanning.set(false);
        });
    };

    let submit_manual = move |_| {
        let text = manual.read().trim().to_string();
        if text.is_empty() {
            store.notify(ToastKind::Info, "Paste or type the address first.");
            return;
        }
        on_scan.call(text);
    };

    let note = status.read().clone().unwrap_or_default();
    let busy = *scanning.read();

    rsx! {
        div { class: "overlay", onclick: move |_| on_close.call(()),
            div { class: "sheet", onclick: move |e| e.stop_propagation(),
                div { class: "sheet-grab" }
                div { class: "row row--between",
                    span { class: "h3 flex1", "Scan a wallet address" }
                    button { class: "icon-btn icon-btn--ghost", r#type: "button", onclick: move |_| on_close.call(()),
                        Icon { name: "close", size: 18 }
                    }
                }
                div { class: "scan-frame mt-16",
                    video { id: "kova-scan-video", class: "scan-video", autoplay: "true", muted: "true", playsinline: "true" }
                    div { class: "scan-corners" }
                }
                if !note.is_empty() {
                    p { class: "small muted center mt-12", "{note}" }
                }
                button { class: "btn btn--secondary mt-16", r#type: "button", disabled: busy, onclick: start,
                    Icon { name: "camera", size: 18 }
                    if busy { "Scanning…" } else { "Start camera" }
                }
                div { class: "divider" }
                Field {
                    label: "Or paste the address".to_string(),
                    value: manual,
                    placeholder: "0x… / T… / bc1…".to_string(),
                    mono: true,
                }
                button { class: "btn btn--primary mt-12", r#type: "button", onclick: submit_manual, "Use this address" }
            }
        }
    }
}
