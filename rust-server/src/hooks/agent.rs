use super::{Config, Invocation, decode, run_ok};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The agent's recommendation and optional reason.
pub struct Answer {
    pub choices: Vec<PathBuf>,
    pub reason: Option<String>,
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
    let choices = value
        .get("delete")
        .and_then(Value::as_array)
        .filter(|a| !a.is_empty() && a.len() <= 16)
        .ok_or("agent output needs one to sixteen eligible delete paths")?;
    let choices = choices
        .iter()
        .map(|p| decode(p.as_str().ok_or("agent plan path must be a string")?))
        .collect::<Result<Vec<_>, String>>()?;
    let reason = value
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(Answer { choices, reason })
}
