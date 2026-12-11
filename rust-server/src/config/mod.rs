mod fields;
mod normal;
mod paths;
mod units;

pub use normal::normalize;
pub use paths::Paths;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// The operator's daemon configuration, reloaded at every wake-up.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub wake_up_interval: Duration,
    pub space_limit_warning: u64,
    pub space_limit_light: u64,
    pub space_limit_emergency: u64,
    pub root: PathBuf,
    pub bin: PathBuf,
    pub valuation_instruction_limit: u64,
    pub agent_script: Option<PathBuf>,
    pub notification_script: Option<PathBuf>,
}

pub fn load(path: &Path) -> Result<Config, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("invalid {}: {e}", path.display()))
}

pub fn parse(text: &str) -> Result<Config, String> {
    let table: toml::Table = text.parse().map_err(|e| format!("{e}"))?;
    let size = |key| fields::string(&table, key).and_then(units::bytes);
    let config = Config {
        wake_up_interval: units::seconds(fields::string(&table, "wake_up_interval")?)?,
        space_limit_warning: size("space_limit_warning")?,
        space_limit_light: size("space_limit_light")?,
        space_limit_emergency: size("space_limit_emergency")?,
        root: fields::path(&table, "root")?,
        bin: fields::path(&table, "bin")?,
        valuation_instruction_limit: fields::integer(&table, "valuation_instruction_limit")?,
        agent_script: fields::optional_path(&table, "agent_script")?,
        notification_script: fields::optional_path(&table, "notification_script")?,
    };
    let ordered = config.space_limit_emergency < config.space_limit_light
        && config.space_limit_light < config.space_limit_warning;
    match ordered {
        true => Ok(config),
        false => Err("space limits must satisfy emergency < light < warning".into()),
    }
}
