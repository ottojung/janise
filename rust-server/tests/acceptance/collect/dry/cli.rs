use super::Env;
use serde_json::json;
use std::path::Path;

/// `janise run --dry` under the given limits; its stdout.
pub fn dry(env: &Env, warning: &str, light: &str, emergency: &str) -> String {
    run(env, warning, light, emergency, None)
}

pub fn run(env: &Env, warning: &str, light: &str, emergency: &str, agent: Option<&Path>) -> String {
    let config = json!({
        "wake_up_interval": "5 minutes",
        "space_limit_warning": warning,
        "space_limit_light": light,
        "space_limit_emergency": emergency,
        "root": env.root,
        "bin": env.root.join(".bin"),
        "valuation_instruction_limit": 1_000_000,
        "valuation_memory_limit": "64MB",
        "output_limit": "1MB",
        "invocation_timeout": "5 seconds",
        "deleted_path_retention": "10 days",
        "agent_script": agent,
        "notification_script": null,
    });
    std::fs::write(env.paths.config_file(), config.to_string()).unwrap();
    let output = env.janise(&["run", "--dry"]);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}
