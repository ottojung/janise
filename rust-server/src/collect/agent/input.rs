use super::{Candidate, Effective, Session, Valuation, encode, select};
use serde_json::{Value, json};

/// The agent's stdin: pressure and every eligible candidate with its valuation.
pub fn input(
    session: &Session,
    candidates: &[Candidate],
    listed: &[(usize, Effective)],
    selection: &select::Selection,
    available: u64,
    available_on: &std::path::Path,
) -> Value {
    let config = session.config;
    let items = session.items;
    let entries: Vec<Value> = listed
        .iter()
        .map(|(index, effective)| {
            json!({
                "path": encode(&candidates[*index].path),
                "mount": encode(&candidates[*index].mount),
                "directory": candidates[*index].directory,
                "registration": effective.registration.map(|i| encode(&items[i].path)),
                "valuation": valuation(&effective.valuation()),
                "failure": effective.failure,
                "estimated_bytes": selection.estimated(*index),
                "recent_moves": session.recent(&candidates[*index]),
            })
        })
        .collect();
    json!({
        "pressure": {
            "available": available,
            "available_on": encode(available_on),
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
        }),
    }
}
