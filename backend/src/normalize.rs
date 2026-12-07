use serde_json::Value;

/// KovaPay responses are documented per-endpoint but some envelopes are not
/// shown in full. Rather than scatter `Value` handling through the routes, the
/// backend normalises every upstream payload here with alias-tolerant helpers.
/// The mobile app only ever sees the DTOs defined in `dto.rs`.
pub fn unwrap_envelope<'a>(value: &'a Value, keys: &[&str]) -> &'a Value {
    for key in keys {
        if let Some(inner) = value.get(*key) {
            if !inner.is_null() {
                return inner;
            }
        }
    }
    if let Some(inner) = value.get("data") {
        if !inner.is_null() {
            return unwrap_envelope(inner, keys);
        }
    }
    value
}

pub fn as_array(value: &Value, keys: &[&str]) -> Vec<Value> {
    let target = unwrap_envelope(value, keys);
    if let Some(items) = target.as_array() {
        return items.clone();
    }
    for key in keys {
        if let Some(items) = value.get(key).and_then(|v| v.as_array()) {
            return items.clone();
        }
    }
    Vec::new()
}

pub fn pick_str(value: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        match value.get(*key) {
            Some(Value::String(s)) if !s.is_empty() => return Some(s.clone()),
            Some(Value::Number(n)) => return Some(n.to_string()),
            _ => {}
        }
    }
    None
}

pub fn pick_f64(value: &Value, keys: &[&str]) -> Option<f64> {
    for key in keys {
        match value.get(*key) {
            Some(Value::Number(n)) => return n.as_f64(),
            Some(Value::String(s)) => {
                if let Ok(parsed) = s.trim().replace(',', "").parse::<f64>() {
                    return Some(parsed);
                }
            }
            _ => {}
        }
    }
    None
}

pub fn pick_bool(value: &Value, keys: &[&str]) -> Option<bool> {
    for key in keys {
        match value.get(*key) {
            Some(Value::Bool(b)) => return Some(*b),
            Some(Value::String(s)) => {
                return Some(matches!(s.to_ascii_lowercase().as_str(), "true" | "1" | "yes"))
            }
            Some(Value::Number(n)) => return Some(n.as_i64().unwrap_or(0) != 0),
            _ => {}
        }
    }
    None
}

/// Renders a decimal amount as a stable string with at most `places` decimals,
/// so money never travels through JSON floats.
pub fn money_string(value: f64, places: usize) -> String {
    let formatted = format!("{value:.places$}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-" {
        "0".to_string()
    } else {
        trimmed.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn finds_nested_values() {
        let payload = json!({ "data": { "virtual_account": { "account_number": "1110039653" } } });
        let inner = unwrap_envelope(&payload, &["virtual_account"]);
        assert_eq!(pick_str(inner, &["account_number"]).unwrap(), "1110039653");
    }

    #[test]
    fn formats_money_without_float_noise() {
        assert_eq!(money_string(1500.50, 8), "1500.5");
        assert_eq!(money_string(0.0, 8), "0");
        assert_eq!(money_string(0.00000001, 8), "0.00000001");
    }
}
