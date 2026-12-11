mod fields;
mod normal;
mod parse;
mod paths;
mod units;

pub use normal::normalize;
pub use parse::{load, parse};
pub use paths::Paths;
use std::path::PathBuf;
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
    pub valuation_memory_limit: u64,
    pub output_limit: u64,
    pub invocation_timeout: Duration,
    pub deleted_path_retention: Duration,
    pub agent_script: Option<PathBuf>,
    pub notification_script: Option<PathBuf>,
}
