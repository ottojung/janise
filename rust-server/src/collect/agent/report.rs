use super::{Answer, Choice, Config, encode, hooks, progress};
use std::path::Path;

pub fn consult(
    script: &Path,
    input: &serde_json::Value,
    config: &Config,
    available_on: &Path,
) -> Result<Answer, String> {
    let _progress = progress("consulting agent for", available_on);
    hooks::consult(script, input, config)
}

/// Log the advisory decision separately from the operation Janise performs.
pub fn decision(answer: &Answer) {
    let action = match &answer.choice {
        Choice::Delete(path) => format!("recommended {}", encode(path)),
        Choice::Abstain => "abstained".into(),
    };
    let reason: String = answer
        .reason
        .as_deref()
        .unwrap_or_default()
        .trim()
        .chars()
        .take(512)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if reason.is_empty() {
        println!("janise: agent {action}");
    } else {
        println!("janise: agent {action}: {reason}");
    }
}
