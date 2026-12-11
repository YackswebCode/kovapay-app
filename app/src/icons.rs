use dioxus::prelude::*;

/// Stroke icon set drawn inline so the app ships without image assets.
#[component]
pub fn Icon(name: String, #[props(default = 20)] size: u32) -> Element {
    let stroke = "currentColor";
    rsx! {
        svg {
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "{stroke}",
            stroke_width: "1.7",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            {glyph(name.as_str())}
        }
    }
}

fn glyph(name: &str) -> Element {
    match name {
        "home" => rsx! {
            path { d: "M3.5 10.8 12 3.8l8.5 7v9.4a.8.8 0 0 1-.8.8h-5v-6.4H9.3V21h-5a.8.8 0 0 1-.8-.8z" }
        },
        "activity" => rsx! {
            path { d: "M3 12h3.6l2.7 7L13 5l2.7 7H21" }
        },
        "wallet" => rsx! {
            path { d: "M3.5 8.2A2.7 2.7 0 0 1 6.2 5.5h11.6a2.7 2.7 0 0 1 2.7 2.7v8.6a2.7 2.7 0 0 1-2.7 2.7H6.2a2.7 2.7 0 0 1-2.7-2.7z" }
            path { d: "M16.2 12.6h3.3" }
            path { d: "M3.5 9.4h13.4" }
        },
        "user" => rsx! {
            circle { cx: "12", cy: "8.4", r: "3.6" }
            path { d: "M4.8 20.2c.6-3.4 3.6-5.4 7.2-5.4s6.6 2 7.2 5.4" }
        },
        "send" => rsx! {
            path { d: "M7.2 16.8 16.8 7.2" }
            path { d: "M8.9 7.2h7.9v7.9" }
        },
        "receive" => rsx! {
            path { d: "M16.8 7.2 7.2 16.8" }
            path { d: "M15.1 16.8H7.2V8.9" }
        },
        "plus" => rsx! {
            path { d: "M12 5.2v13.6" }
            path { d: "M5.2 12h13.6" }
        },
        "chevron_right" => rsx! { path { d: "m9.5 5.5 6.5 6.5-6.5 6.5" } },
        "chevron_left" => rsx! { path { d: "m14.5 5.5-6.5 6.5 6.5 6.5" } },
        "chevron_down" => rsx! { path { d: "m5.5 9.5 6.5 6.5 6.5-6.5" } },
        "close" => rsx! {
            path { d: "m6.5 6.5 11 11" }
            path { d: "m17.5 6.5-11 11" }
        },
        "check" => rsx! { path { d: "m5 12.6 4.6 4.6L19 7.6" } },
        "copy" => rsx! {
            rect { x: "8.6", y: "8.6", width: "11", height: "11", rx: "2.4" }
            path { d: "M15.4 5.4H7a2.6 2.6 0 0 0-2.6 2.6v8.4" }
        },
        "qr" => rsx! {
            rect { x: "3.8", y: "3.8", width: "6.4", height: "6.4", rx: "1.4" }
            rect { x: "13.8", y: "3.8", width: "6.4", height: "6.4", rx: "1.4" }
            rect { x: "3.8", y: "13.8", width: "6.4", height: "6.4", rx: "1.4" }
            path { d: "M13.8 13.8h3v3h-3z" }
            path { d: "M20.2 17.4v2.8h-3" }
        },
        "scan" => rsx! {
            path { d: "M4 8.4V5.6A1.6 1.6 0 0 1 5.6 4h2.8" }
            path { d: "M15.6 4h2.8A1.6 1.6 0 0 1 20 5.6v2.8" }
            path { d: "M20 15.6v2.8a1.6 1.6 0 0 1-1.6 1.6h-2.8" }
            path { d: "M8.4 20H5.6A1.6 1.6 0 0 1 4 18.4v-2.8" }
            path { d: "M4 12h16" }
        },
        "eye" => rsx! {
            path { d: "M2.8 12S6.2 6 12 6s9.2 6 9.2 6-3.4 6-9.2 6-9.2-6-9.2-6z" }
            circle { cx: "12", cy: "12", r: "2.9" }
        },
        "eye_off" => rsx! {
            path { d: "M4.2 4.2 19.8 19.8" }
            path { d: "M9.9 5.4A9.6 9.6 0 0 1 12 5.2c5.8 0 9.2 6 9.2 6a15 15 0 0 1-3 3.6" }
            path { d: "M6.4 7.4C4.1 9.1 2.8 11.2 2.8 11.2s3.4 6 9.2 6c1.2 0 2.3-.2 3.3-.6" }
        },
        "lock" => rsx! {
            rect { x: "4.8", y: "10.4", width: "14.4", height: "9.6", rx: "2.4" }
            path { d: "M8.4 10.4V7.8a3.6 3.6 0 0 1 7.2 0v2.6" }
        },
        "shield" => rsx! {
            path { d: "M12 3.4 19.4 6v5.8c0 4.2-3 7.4-7.4 8.8-4.4-1.4-7.4-4.6-7.4-8.8V6z" }
            path { d: "m8.9 12.1 2.2 2.2 4-4.2" }
        },
        "bell" => rsx! {
            path { d: "M6.4 9.6a5.6 5.6 0 0 1 11.2 0c0 4.2 1.4 5.8 1.4 5.8H5s1.4-1.6 1.4-5.8z" }
            path { d: "M10.2 18.6a2 2 0 0 0 3.6 0" }
        },
        "bank" => rsx! {
            path { d: "M3.6 9.6 12 4l8.4 5.6" }
            path { d: "M5.6 9.6v8.2M10 9.6v8.2M14 9.6v8.2M18.4 9.6v8.2" }
            path { d: "M3.6 20.2h16.8" }
        },
        "logout" => rsx! {
            path { d: "M9.6 20H5.4a1.8 1.8 0 0 1-1.8-1.8V5.8A1.8 1.8 0 0 1 5.4 4h4.2" }
            path { d: "m15.4 8.4 3.6 3.6-3.6 3.6" }
            path { d: "M19 12H9.4" }
        },
        "trash" => rsx! {
            path { d: "M4.8 7.2h14.4" }
            path { d: "M9.4 7.2V5.4a1.4 1.4 0 0 1 1.4-1.4h2.4a1.4 1.4 0 0 1 1.4 1.4v1.8" }
            path { d: "M6.6 7.2l.8 12a1.6 1.6 0 0 0 1.6 1.5h6a1.6 1.6 0 0 0 1.6-1.5l.8-12" }
        },
        "alert" => rsx! {
            path { d: "M12 4.4 21 19.6H3z" }
            path { d: "M12 9.6v4.2" }
            path { d: "M12 16.8h.01" }
        },
        "info" => rsx! {
            circle { cx: "12", cy: "12", r: "8.6" }
            path { d: "M12 11v5.2" }
            path { d: "M12 7.9h.01" }
        },
        "refresh" => rsx! {
            path { d: "M20 12a8 8 0 1 1-2.6-5.9" }
            path { d: "M20 4.6V10h-5.4" }
        },
        "search" => rsx! {
            circle { cx: "11", cy: "11", r: "6.2" }
            path { d: "m15.6 15.6 4 4" }
        },
        "camera" => rsx! {
            path { d: "M4.4 8.6h2.9l1.4-2.2h6.6l1.4 2.2h2.9a1.6 1.6 0 0 1 1.6 1.6v8.2a1.6 1.6 0 0 1-1.6 1.6H4.4a1.6 1.6 0 0 1-1.6-1.6v-8.2a1.6 1.6 0 0 1 1.6-1.6z" }
            circle { cx: "12", cy: "13.9", r: "3.2" }
        },
        "arrow_left" => rsx! {
            path { d: "M20 12H4.4" }
            path { d: "m10 5.6-6.4 6.4 6.4 6.4" }
        },
        "key" => rsx! {
            circle { cx: "8.4", cy: "15.6", r: "3.6" }
            path { d: "m11 13 7.6-7.6" }
            path { d: "m16.2 7.8 2 2" }
            path { d: "m14 10 2 2" }
        },
        "devices" => rsx! {
            rect { x: "3.4", y: "5", width: "11", height: "9", rx: "1.6" }
            path { d: "M7 18.8h4" }
            rect { x: "16.4", y: "8.4", width: "4.4", height: "10.6", rx: "1.4" }
        },
        "phone" => rsx! {
            rect { x: "7", y: "2.8", width: "10", height: "18.4", rx: "2.4" }
            path { d: "M11 18.4h2" }
        },
        "mail" => rsx! {
            rect { x: "3.4", y: "5.6", width: "17.2", height: "12.8", rx: "2.2" }
            path { d: "m4.4 7.6 7.6 5.6 7.6-5.6" }
        },
        "calendar" => rsx! {
            rect { x: "3.8", y: "5.4", width: "16.4", height: "14.8", rx: "2.2" }
            path { d: "M3.8 10h16.4" }
            path { d: "M8.4 3.4v4M15.6 3.4v4" }
        },
        "sparkle" => rsx! {
            path { d: "M12 3.6l1.9 5.1 5.1 1.9-5.1 1.9L12 17.6l-1.9-5.1L5 10.6l5.1-1.9z" }
        },
        "share" => rsx! {
            path { d: "M12 3.6v10.8" }
            path { d: "m8.2 7.4 3.8-3.8 3.8 3.8" }
            path { d: "M5.4 14v5.4a1 1 0 0 0 1 1h11.2a1 1 0 0 0 1-1V14" }
        },
        "filter" => rsx! {
            path { d: "M4 6.4h16" }
            path { d: "M6.8 12h10.4" }
            path { d: "M10 17.6h4" }
        },
        "more" => rsx! {
            circle { cx: "6", cy: "12", r: "1.1" }
            circle { cx: "12", cy: "12", r: "1.1" }
            circle { cx: "18", cy: "12", r: "1.1" }
        },
        _ => rsx! {
            circle { cx: "12", cy: "12", r: "8.4" }
        },
    }
}

/// Asset icon from the cryptocurrency-icons CDN, with a branded fallback.
/// The letter sits *behind* the image and only appears when the CDN icon
/// fails to load, so real icons are never covered by a letter.
#[component]
pub fn AssetGlyph(symbol: String, #[props(default = 42)] size: u32) -> Element {
    let sym = symbol.trim().to_ascii_lowercase();
    let url = crypto_svg_url(&sym);
    let (bg, fg, glyph, font_size) = style_for(&symbol);
    // Unknown tokens fall back to their first letter, never to a bullet.
    let initials = symbol
        .trim()
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    let fallback = if glyph == "•" { initials } else { glyph.to_string() };
    let radius = (size as f32 * 0.32).round() as u32;
    let mut failed = use_signal(|| false);
    let show_letter = *failed.read();
    rsx! {
        div {
            style: "width:{size}px;height:{size}px;border-radius:{radius}px;overflow:hidden;flex:none;background-color:{bg};display:flex;align-items:center;justify-content:center;position:relative",
            if show_letter {
                span {
                    style: "position:absolute;inset:0;display:flex;align-items:center;justify-content:center;color:{fg};font-size:{font_size}px;font-weight:700;font-family:Inter,-apple-system,Segoe UI,Roboto,sans-serif",
                    "{fallback}"
                }
            } else {
                img {
                    src: "{url}",
                    alt: "",
                    draggable: "false",
                    style: "position:absolute;inset:0;width:100%;height:100%;object-fit:contain;display:block",
                    onerror: move |_| failed.set(true),
                }
            }
        }
    }
}

/// Network icon uses the same crypto CDN icon as the network's native asset.
#[component]
pub fn NetworkGlyph(icon: String, label: String, #[props(default = 42)] size: u32) -> Element {
    let symbol = network_icon_symbol(&icon, &label);
    let url = crypto_svg_url(&symbol);
    let (bg, fg, glyph, font_size) = style_for(&symbol);
    let radius = (size as f32 * 0.32).round() as u32;
    let initials = label.chars().next().unwrap_or('N').to_uppercase().to_string();
    let fallback = if glyph == "•" { initials } else { glyph.to_string() };
    let mut failed = use_signal(|| false);
    let show_letter = *failed.read();
    rsx! {
        div {
            style: "width:{size}px;height:{size}px;border-radius:{radius}px;overflow:hidden;flex:none;background-color:{bg};display:flex;align-items:center;justify-content:center;position:relative;border:1px solid rgba(16,52,36,.08);",
            if show_letter {
                span {
                    style: "position:absolute;inset:0;display:flex;align-items:center;justify-content:center;color:{fg};font-size:{font_size}px;font-weight:700;font-family:Inter,-apple-system,Segoe UI,Roboto,sans-serif",
                    "{fallback}"
                }
            } else {
                img {
                    src: "{url}",
                    alt: "",
                    draggable: "false",
                    style: "position:absolute;inset:0;width:100%;height:100%;object-fit:contain;display:block",
                    onerror: move |_| failed.set(true),
                }
            }
        }
    }
}

fn crypto_svg_url(symbol: &str) -> String {
    format!(
        "https://cdn.jsdelivr.net/gh/atomiclabs/cryptocurrency-icons@1a63530be6e374711a8554f31b17e4cb92c25fa5/svg/color/{}.svg",
        symbol.trim().to_ascii_lowercase()
    )
}

fn network_icon_symbol(icon: &str, label: &str) -> String {
    let key = icon.trim().to_ascii_lowercase();
    match key.as_str() {
        "eth" | "ethereum" => "eth".into(),
        "bnb" | "bsc" => "bnb".into(),
        "pol" | "polygon" | "matic" => "matic".into(),
        "trx" | "tron" => "trx".into(),
        "sol" | "solana" => "sol".into(),
        "btc" | "bitcoin" => "btc".into(),
        "arb" | "arbitrum" => "eth".into(),
        "op" | "optimism" => "eth".into(),
        "base" => "eth".into(),
        "avax" | "avalanche" => "avax".into(),
        "ftm" | "fantom" => "ftm".into(),
        "cro" | "cronos" => "cro".into(),
        "linea" | "scroll" | "zksync" => "eth".into(),
        "celo" => "celo".into(),
        "mnt" | "mantle" => "mnt".into(),
        "ltc" | "litecoin" => "ltc".into(),
        "doge" | "dogecoin" => "doge".into(),
        "xrp" => "xrp".into(),
        "xlm" | "stellar" => "xlm".into(),
        _ => {
            let l = label.to_ascii_lowercase();
            if l.contains("ethereum") || l.contains("arbitrum") || l.contains("optimism") || l.contains("base") { "eth".into() }
            else if l.contains("bnb") { "bnb".into() }
            else if l.contains("polygon") { "matic".into() }
            else if l.contains("tron") { "trx".into() }
            else if l.contains("solana") { "sol".into() }
            else if l.contains("bitcoin") { "btc".into() }
            else if l.contains("avalanche") { "avax".into() }
            else if l.contains("litecoin") { "ltc".into() }
            else if l.contains("doge") { "doge".into() }
            else if l.contains("xrp") { "xrp".into() }
            else if l.contains("stellar") { "xlm".into() }
            else { "generic".into() }
        }
    }
}

fn style_for(symbol: &str) -> (&'static str, &'static str, &'static str, u32) {
    match symbol.to_ascii_uppercase().as_str() {
        "BTC" => ("#F7931A", "#FFFFFF", "₿", 24),
        "ETH" => ("#627EEA", "#FFFFFF", "Ξ", 24),
        "USDT" => ("#26A17B", "#FFFFFF", "₮", 22),
        "USDC" => ("#2775CA", "#FFFFFF", "$", 22),
        "BNB" => ("#F3BA2F", "#1A1A1A", "B", 22),
        "SOL" => ("#141B2A", "#14F195", "S", 22),
        "TRX" => ("#EF0027", "#FFFFFF", "T", 22),
        "POL" | "MATIC" => ("#8247E5", "#FFFFFF", "P", 22),
        "AVAX" => ("#E84142", "#FFFFFF", "A", 22),
        "LTC" => ("#345D9D", "#FFFFFF", "Ł", 22),
        "DOGE" => ("#C2A633", "#FFFFFF", "D", 22),
        "XRP" => ("#23292F", "#FFFFFF", "X", 22),
        "XLM" => ("#0B0E11", "#00D05A", "X", 22),
        "DAI" => ("#F5AC37", "#1A1A1A", "D", 22),
        "LINK" => ("#2A5ADA", "#FFFFFF", "L", 22),
        "UNI" => ("#FF007A", "#FFFFFF", "U", 22),
        "WBTC" => ("#F7931A", "#FFFFFF", "₿", 22),
        "BTCB" => ("#F7931A", "#FFFFFF", "₿", 22),
        "CBBTC" => ("#0052FF", "#FFFFFF", "₿", 22),
        "WETH" => ("#627EEA", "#FFFFFF", "Ξ", 22),
        "ARB" => ("#213147", "#28A0F0", "A", 22),
        "OP" => ("#FF0420", "#FFFFFF", "O", 22),
        "AERO" => ("#0E76FD", "#FFFFFF", "A", 22),
        "CUSD" => ("#FCFF52", "#1A1A1A", "C", 22),
        "FDUSD" => ("#0F9D58", "#FFFFFF", "F", 22),
        "CAKE" => ("#592F86", "#FFFFFF", "C", 22),
        "FTM" => ("#1969FF", "#FFFFFF", "F", 22),
        "CRO" => ("#103E93", "#FFFFFF", "C", 22),
        "CELO" => ("#FCFF52", "#1A1A1A", "C", 22),
        "MNT" => ("#1B1B1F", "#FFFFFF", "M", 22),
        _ => ("#123524", "#7AE7A8", "•", 22),
    }
}

/// The wordmark used on the welcome and lock screens.
#[component]
pub fn Wordmark(#[props(default = false)] dark: bool) -> Element {
    rsx! {
        div { class: "brand",
            div { class: if dark { "brand-mark brand-mark--dark" } else { "brand-mark" }, "K" }
            span { "KovaPay" }
        }
    }
}
