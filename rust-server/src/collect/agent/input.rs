use super::{Candidate, Effective, Session, Valuation, encode};
use serde_json::{Value, json};

/// The agent's stdin: pressure and every eligible candidate with its valuation.
pub fn input(
    session: &Session,
    candidates: &[Candidate],
    listed: &[(usize, Effective)],
    available: u64,
) -> Value {
    let config = session.config;
    let items = session.items;
    let entries: Vec<Value> = listed
        .iter()
        .map(|(index, effective)| {
            let failures: Vec<Value> = effective
                .failures
                .iter()
                .map(|(i, reason)| json!({"registration": encode(&items[*i].path), "reason": reason}))
                .collect();
            json!({
                "path": encode(&candidates[*index].path),
                "directory": candidates[*index].directory,
                "registration": effective.source.as_ref().map(|(i, _)| encode(&items[*i].path)),
                "valuation": effective.source.as_ref().map(|(_, v)| valuation(v)),
                "failures": failures,
            })
        })
        .collect();
    json!({
        "pressure": {
            "available": available,
            "space_limit_warning": config.space_limit_warning,
            "space_limit_light": config.space_limit_light,
            "space_limit_emergency": config.space_limit_emergency,
        },
        "candidates": entries,
    })
}

fn valuation(valuation: &Valuation) -> Value {
    match valuation {
        Valuation::Infinite { text } => json!({"permanent_loss": "INFINITE", "text": text}),
        Valuation::Finite(finite) => json!({
            "recovery_seconds": finite.recovery_seconds,
            "permanent_loss": finite.permanent_loss.name(),
            "text": finite.text,
            "why_so_much_space": finite.why_so_much_space,
        }),
    }
}
