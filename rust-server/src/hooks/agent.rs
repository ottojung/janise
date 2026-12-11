use super::{Config, Invocation, decode, run_ok};
use serde_json::Value;
use std::path::{Path, PathBuf};

pub enum Choice {
    Delete(PathBuf),
    Abstain,
}

/// The agent's decision and its space negotiation requests.
pub struct Answer {
    pub choice: Choice,
    pub warn: Vec<Result<(PathBuf, String), String>>,
}

pub fn consult(script: &Path, input: &Value, config: &Config) -> Result<Answer, String> {
    let output = run_ok(Invocation {
        program: script,
        args: Vec::new(),
        stdin: Some(input.to_string().into_bytes()),
        cwd: &config.root,
        capture: Some(config.output_limit),
        timeout: config.invocation_timeout,
    })?;
    let value: Value =
        serde_json::from_slice(&output).map_err(|e| format!("agent output is not JSON: {e}"))?;
    let choice = match (value.get("delete"), value.get("abstain")) {
        (Some(Value::String(path)), None) => Choice::Delete(decode(path)?),
        (None, Some(Value::Bool(true))) => Choice::Abstain,
        _ => return Err("agent output needs either delete or abstain: true".into()),
    };
    let warn = match value.get("warn") {
        None => Vec::new(),
        Some(Value::Array(entries)) => entries.iter().map(entry).collect(),
        Some(_) => vec![Err("agent warn is not a list".into())],
    };
    Ok(Answer { choice, warn })
}

fn entry(value: &Value) -> Result<(PathBuf, String), String> {
    let text = |key| value.get(key).and_then(Value::as_str);
    match (text("path"), text("reason")) {
        (Some(path), Some(reason)) => Ok((decode(path)?, reason.into())),
        _ => Err(format!("agent warning {value} needs path and reason")),
    }
}
