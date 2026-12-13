use super::{Config, Invocation, decode, run_ok};
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The agent's recommendation and optional reason.
pub struct Answer {
    pub choice: PathBuf,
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
    let choice = value
        .get("delete")
        .and_then(Value::as_str)
        .ok_or("agent output needs an eligible delete path")?;
    let choice = decode(choice)?;
    let reason = value
        .get("reason")
        .and_then(Value::as_str)
        .map(str::to_owned);
    Ok(Answer { choice, reason })
}
