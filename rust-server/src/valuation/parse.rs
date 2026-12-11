use super::{Finite, Loss, Valuation};
use serde_json::{Map, Value};

/// Parse the JSON object a valuation printed on stdout.
pub fn parse(output: &[u8]) -> Result<Valuation, String> {
    let value: Value =
        serde_json::from_slice(output).map_err(|e| format!("malformed valuation output: {e}"))?;
    let object = value
        .as_object()
        .ok_or("valuation output is not a JSON object")?;
    let text = optional(object, "text")?;
    let loss = match object.get("permanent_loss").and_then(Value::as_str) {
        Some("INFINITE") => return Ok(Valuation::Infinite { text }),
        Some("NONE") => Loss::None,
        Some("MINOR") => Loss::Minor,
        Some("MAJOR") => Loss::Major,
        Some("CRITICAL") => Loss::Critical,
        Some("UNKNOWN") => Loss::Unknown,
        _ => return Err("valuation lacks a valid permanent_loss".into()),
    };
    let recovery_seconds = match object.get("recovery_seconds") {
        Some(Value::Null) => None,
        Some(value) => Some(
            value
                .as_f64()
                .filter(|s| s.is_finite() && *s >= 0.0)
                .map(|s| if s == 0.0 { 0.0 } else { s })
                .ok_or("recovery_seconds must be a nonnegative number or null")?,
        ),
        None => return Err("valuation lacks recovery_seconds".into()),
    };
    Ok(Valuation::Finite(Finite {
        recovery_seconds,
        permanent_loss: loss,
        text,
        why_so_much_space: optional(object, "why_so_much_space")?,
    }))
}

fn optional(object: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match object.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{key} must be a string")),
    }
}
