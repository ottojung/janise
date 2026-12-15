use super::{Path, Valuation, registry::encode, valuation::Target};
use serde_json::json;

pub fn print(
    path: &Path,
    registration: Option<&Path>,
    module: Option<&Path>,
    evaluated: Option<&Path>,
    result: Result<Valuation, String>,
) -> Result<(), String> {
    let failure = result.as_ref().err();
    let unknown = Valuation::unknown();
    let (loss, recovery, text, subpath, invalid_subpath) = match result.as_ref().unwrap_or(&unknown)
    {
        Valuation::Infinite { text } => ("INFINITE", None, text, None, false),
        Valuation::Finite(value) => (
            value.permanent_loss.name(),
            value.recovery_seconds,
            &value.text,
            match &value.target {
                Target::Below(p) => Some(encode(p)),
                _ => None,
            },
            matches!(value.target, Target::Invalid),
        ),
    };
    let output = json!({
        "path": encode(path), "registration": registration.map(encode),
        "module": module.map(encode), "evaluated_path": evaluated.map(encode),
        "permanent_loss": loss, "recovery_seconds": recovery, "text": text,
        "subpath": subpath, "invalid_subpath": invalid_subpath, "failure": failure,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?
    );
    result.map(drop)
}
