use super::{Config, fields, units};
use std::path::Path;

pub fn load(path: &Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("invalid {}: {e}", path.display()))
}

pub fn parse(text: &str) -> Result<Config, String> {
    let value: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let table = value
        .as_object()
        .ok_or("the configuration must be a JSON object")?;
    let size = |key| fields::string(table, key).and_then(units::bytes);
    let seconds = |key| fields::string(table, key).and_then(units::seconds);
    let config = Config {
        wake_up_interval: seconds("wake_up_interval")?,
        space_limit_warning: size("space_limit_warning")?,
        space_limit_light: size("space_limit_light")?,
        space_limit_emergency: size("space_limit_emergency")?,
        root: fields::path(table, "root")?,
        bin: fields::path(table, "bin")?,
        valuation_instruction_limit: fields::integer(table, "valuation_instruction_limit")?,
        valuation_memory_limit: size("valuation_memory_limit")?,
        output_limit: size("output_limit")?,
        invocation_timeout: seconds("invocation_timeout")?,
        deleted_path_retention: seconds("deleted_path_retention")?,
        agent_script: fields::path_or_null(table, "agent_script")?,
        notification_script: fields::path_or_null(table, "notification_script")?,
    };
    let ordered = config.space_limit_emergency < config.space_limit_light
        && config.space_limit_light < config.space_limit_warning;
    match ordered {
        true => Ok(config),
        false => Err("space limits must satisfy emergency < light < warning".into()),
    }
}
