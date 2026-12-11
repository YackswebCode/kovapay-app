/// Client-side validation mirrors the server rules so users get instant
/// feedback, while the server remains the authority.

pub fn email_valid(email: &str) -> bool {
    let email = email.trim();
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
        && email.len() >= 6
}

#[derive(Debug, Clone, PartialEq)]
pub struct PasswordRule {
    pub label: &'static str,
    pub met: bool,
}

pub fn password_rules(password: &str, email: &str) -> Vec<PasswordRule> {
    vec![
        PasswordRule { label: "At least 8 characters", met: password.chars().count() >= 8 },
        PasswordRule {
            label: "A number and a letter",
            met: password.chars().any(|c| c.is_ascii_digit())
                && password.chars().any(|c| c.is_alphabetic()),
        },
        PasswordRule {
            label: "Not your email address",
            met: !password.eq_ignore_ascii_case(email.trim()),
        },
    ]
}

pub fn password_valid(password: &str, email: &str) -> bool {
    password_rules(password, email).iter().all(|r| r.met)
}

pub fn pin_valid(pin: &str) -> bool {
    if pin.len() != 4 || !pin.chars().all(|c| c.is_ascii_digit()) {
        return false;
    }
    let bytes = pin.as_bytes();
    if bytes.windows(2).all(|w| w[0] == w[1]) {
        return false;
    }
    !(b"0123456789".windows(4).any(|w| w == bytes) || b"9876543210".windows(4).any(|w| w == bytes))
}

pub fn pin_problem(pin: &str) -> Option<&'static str> {
    if pin.len() != 4 {
        return Some("Your PIN must be 4 digits");
    }
    if !pin.chars().all(|c| c.is_ascii_digit()) {
        return Some("Use digits only");
    }
    if !pin_valid(pin) {
        return Some("Choose a less obvious PIN");
    }
    None
}

/// Parses a user-entered amount. Rejects separators that would be ambiguous and
/// keeps at most 8 decimals.
pub fn parse_amount(input: &str) -> Option<f64> {
    let cleaned: String = input
        .trim()
        .replace(',', "")
        .replace('₦', "")
        .replace('$', "")
        .trim()
        .to_string();
    if cleaned.is_empty() {
        return None;
    }
    if cleaned.starts_with('-') || cleaned.starts_with('+') {
        return None;
    }
    let decimals = cleaned.split_once('.').map(|(_, frac)| frac.len()).unwrap_or(0);
    if decimals > 8 {
        return None;
    }
    if !cleaned.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let value: f64 = cleaned.parse().ok()?;
    if !value.is_finite() || value <= 0.0 {
        return None;
    }
    Some(value)
}

pub fn account_number_valid(number: &str) -> bool {
    number.trim().len() == 10 && number.trim().chars().all(|c| c.is_ascii_digit())
}

pub fn address_valid(network: &str, address: &str) -> bool {
    let address = address.trim();
    if address.len() < 20 || address.len() > 128 || address.contains(char::is_whitespace) {
        return false;
    }
    match network {
        "ethereum" | "bsc" | "polygon" | "arbitrum" | "optimism" | "base" | "avalanche"
        | "fantom" | "cronos" | "linea" | "scroll" | "zksync" | "celo" | "mantle" => {
            address.starts_with("0x")
                && address.len() == 42
                && address[2..].chars().all(|c| c.is_ascii_hexdigit())
        }
        "tron" => address.starts_with('T') && address.len() == 34,
        "bitcoin" => address.starts_with("bc1") || address.starts_with('1') || address.starts_with('3'),
        "litecoin" => address.starts_with("ltc1") || address.starts_with('L'),
        "dogecoin" => address.starts_with('D'),
        "xrp" => address.starts_with('r') && address.len() >= 25,
        "stellar" => address.starts_with('G') && address.len() == 56,
        _ => true,
    }
}

/// QR codes in the wild carry URI schemes (`ethereum:0x..?value=1.5`) and plain
/// addresses. This extracts a usable address and any embedded amount.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ScannedPayment {
    pub address: String,
    pub amount: Option<String>,
    pub network_hint: Option<String>,
}

pub fn parse_scanned_address(raw: &str) -> Option<ScannedPayment> {
    let text = raw.trim();
    if text.is_empty() || text.len() > 512 {
        return None;
    }
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") {
        return None;
    }

    let (scheme, rest) = match text.split_once(':') {
        Some((scheme, rest))
            if rest.starts_with("0x")
                || rest.starts_with('T')
                || rest.starts_with("bc1")
                || rest.starts_with("ltc1") =>
        {
            (Some(scheme.to_ascii_lowercase()), rest)
        }
        _ => (None, text),
    };

    let (address, query) = match rest.split_once('?') {
        Some((address, query)) => (address, Some(query)),
        None => (rest, None),
    };

    let address = address.trim().to_string();
    if address.len() < 20 {
        return None;
    }

    let mut amount = None;
    if let Some(query) = query {
        for pair in query.split('&') {
            if let Some((key, value)) = pair.split_once('=') {
                if key.eq_ignore_ascii_case("value")
                    || key.eq_ignore_ascii_case("amount")
                {
                    if parse_amount(value).is_some() {
                        amount = Some(value.to_string());
                    }
                }
            }
        }
    }

    Some(ScannedPayment { address, amount, network_hint: scheme })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_rules() {
        assert!(email_valid("ada@kovapay.online"));
        assert!(!email_valid("ada@kovapay"));
        assert!(email_valid(" ada@kovapay.online "));
        assert!(!email_valid("ada kovapay@online.ng"));
        assert!(!email_valid("ada@.online"));
    }

    #[test]
    fn pin_rules_reject_obvious_codes() {
        assert!(pin_valid("4917"));
        assert!(!pin_valid("1111"));
        assert!(!pin_valid("1234"));
        assert!(!pin_valid("4321"));
        assert!(!pin_valid("12"));
    }

    #[test]
    fn amount_rules() {
        assert_eq!(parse_amount("1,500.50"), Some(1500.5));
        assert_eq!(parse_amount("0"), None);
        assert_eq!(parse_amount("-4"), None);
        assert_eq!(parse_amount("1.123456789"), None);
    }

    #[test]
    fn scanned_payloads() {
        let plain = parse_scanned_address("0x52908400098527886E0F7030069857D2E4169EE7").unwrap();
        assert_eq!(plain.amount, None);

        let uri = parse_scanned_address(
            "ethereum:0x52908400098527886E0F7030069857D2E4169EE7?value=1.5",
        )
        .unwrap();
        assert_eq!(uri.amount.as_deref(), Some("1.5"));
        assert_eq!(uri.network_hint.as_deref(), Some("ethereum"));

        assert!(parse_scanned_address("https://kovapay.online/pay/abc").is_none());
        assert!(parse_scanned_address("0x123").is_none());
    }

    #[test]
    fn addresses_are_network_aware() {
        assert!(address_valid("ethereum", "0x52908400098527886E0F7030069857D2E4169EE7"));
        assert!(!address_valid("tron", "0x52908400098527886E0F7030069857D2E4169EE7"));
    }
}
