use super::{Answer, Choice, encode};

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
