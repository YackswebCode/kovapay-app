use qrcode::render::svg;
use qrcode::{EcLevel, QrCode};

/// Renders a scannable SVG QR code for a deposit address. SVG keeps the code
/// crisp at any density and lets the UI style it with the brand palette.
pub fn address_qr_svg(data: &str, dark: &str, light: &str) -> Option<String> {
    let payload = data.trim();
    if payload.is_empty() {
        return None;
    }
    let code = QrCode::with_error_correction_level(payload.as_bytes(), EcLevel::M).ok()?;
    Some(
        code.render::<svg::Color>()
            .quiet_zone(true)
            .min_dimensions(240, 240)
            .dark_color(svg::Color(dark))
            .light_color(svg::Color(light))
            .build(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_svg_for_an_address() {
        let svg = address_qr_svg("0x52908400098527886E0F7030069857D2E4169EE7", "#052A17", "#FFFFFF")
            .expect("qr");
        assert!(svg.contains("<svg"));
        assert!(svg.len() > 500);
    }

    #[test]
    fn rejects_empty_payloads() {
        assert!(address_qr_svg("", "#000", "#fff").is_none());
    }
}
