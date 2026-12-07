//! Presentation formatting helpers. Currency strings arrive from the API as
//! decimals; the UI never re-parses money into floats for display.

use chrono::{DateTime, Datelike, Local, Utc};

/// "₦1,250,000.00" — grouped, always two decimals for fiat.
pub fn naira(amount: &str) -> String {
    let (whole, fraction) = split_amount(amount);
    let grouped = group_thousands(&whole);
    let fraction = fraction.map(|f| format!("{:0<2}", &f[..f.len().min(2)])).unwrap_or_else(|| "00".into());
    format!("₦{grouped}.{fraction}")
}

/// "₦1.25M" for compact tiles where space is tight.
pub fn naira_compact(amount: &str) -> String {
    let value: f64 = amount.parse().unwrap_or(0.0);
    if value >= 1_000_000_000.0 {
        format!("₦{:.2}B", value / 1_000_000_000.0)
    } else if value >= 1_000_000.0 {
        format!("₦{:.2}M", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("₦{:.1}K", value / 1_000.0)
    } else {
        format!("₦{value:.0}")
    }
}

/// Trims trailing zeros so 0.10000000 reads as "0.1".
pub fn crypto_amount(amount: &str) -> String {
    let trimmed = amount.trim();
    if trimmed.is_empty() {
        return "0".into();
    }
    if trimmed.contains('.') {
        let trimmed = trimmed.trim_end_matches('0').trim_end_matches('.');
        if trimmed.is_empty() || trimmed == "-" {
            return "0".into();
        }
        return trimmed.to_string();
    }
    trimmed.to_string()
}

/// Keeps long addresses readable without hiding their ends.
pub fn short_address(address: &str) -> String {
    let address = address.trim();
    if address.chars().count() <= 16 {
        return address.to_string();
    }
    let chars: Vec<char> = address.chars().collect();
    let head: String = chars[..8].iter().collect();
    let tail: String = chars[chars.len() - 6..].iter().collect();
    format!("{head}…{tail}")
}

/// "2 min ago", "Yesterday, 4:12 PM"
pub fn relative_time(rfc3339: &str) -> String {
    let Some(when) = parse(rfc3339) else { return String::new() };
    let now = Utc::now();
    let delta = now.signed_duration_since(when);
    let seconds = delta.num_seconds();
    if seconds < 60 {
        return "Just now".into();
    }
    if seconds < 3_600 {
        let minutes = seconds / 60;
        return format!("{minutes} min ago");
    }
    if seconds < 86_400 {
        let hours = seconds / 3_600;
        return format!("{hours} hr ago");
    }
    let local = when.with_timezone(&Local);
    if seconds < 172_800 {
        return format!("Yesterday, {}", local.format("%-I:%M %p"));
    }
    if local.year() == Local::now().year() {
        return local.format("%-d %b, %-I:%M %p").to_string();
    }
    local.format("%-d %b %Y").to_string()
}

/// "Today" / "Yesterday" / "12 Mar 2025" for activity group headers.
pub fn day_label(rfc3339: &str) -> String {
    let Some(when) = parse(rfc3339) else { return "Earlier".into() };
    let local = when.with_timezone(&Local);
    let today = Local::now().date_naive();
    let date = local.date_naive();
    if date == today {
        "Today".into()
    } else if date == today.pred_opt().unwrap_or(today) {
        "Yesterday".into()
    } else if local.year() == Local::now().year() {
        local.format("%-d %b").to_string()
    } else {
        local.format("%-d %b %Y").to_string()
    }
}

fn parse(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|dt| dt.with_timezone(&Utc))
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M:%S%.f")
                .ok()
                .map(|naive| naive.and_utc())
        })
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(value, "%Y-%m-%d %H:%M:%S")
                .ok()
                .map(|naive| naive.and_utc())
        })
}

fn split_amount(amount: &str) -> (String, Option<String>) {
    let cleaned = amount.trim().trim_start_matches('-');
    match cleaned.split_once('.') {
        Some((whole, fraction)) => (whole.to_string(), Some(fraction.to_string())),
        None => (cleaned.to_string(), None),
    }
}

fn group_thousands(digits: &str) -> String {
    let negative = digits.starts_with('-');
    let digits = digits.trim_start_matches('-');
    let mut out = String::new();
    for (index, ch) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    let grouped: String = out.chars().rev().collect();
    if negative {
        format!("-{grouped}")
    } else {
        grouped
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn naira_formats_with_grouping() {
        assert_eq!(naira("1250000"), "₦1,250,000.00");
        assert_eq!(naira("1500.5"), "₦1,500.50");
        assert_eq!(naira("0"), "₦0.00");
    }

    #[test]
    fn crypto_keeps_significant_decimals() {
        assert_eq!(crypto_amount("0.10000000"), "0.1");
        assert_eq!(crypto_amount("12.00000000"), "12");
        assert_eq!(crypto_amount(""), "0");
    }

    #[test]
    fn addresses_are_abbreviated() {
        assert_eq!(
            short_address("0x52908400098527886E0F7030069857D2E4169EE7"),
            "0x529084…169EE7"
        );
        assert_eq!(short_address("TQrY8bkbpXbYh1sV"), "TQrY8bkbpXbYh1sV");
    }

    #[test]
    fn compact_currency() {
        assert_eq!(naira_compact("2500000"), "₦2.50M");
        assert_eq!(naira_compact("800"), "₦800");
    }
}
