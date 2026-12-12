mod dispatch;
pub(in crate::collect) mod progress;
mod wake;

use super::retain;
use super::{
    Bins, Config, Dry, Item, Mount, Paths, World, bin, collect, encode, forecast, load, measure,
    pool,
};
use bin::{initialize, recover};
use dispatch::run as round;
pub use wake::{dry_run, run_wake, wake_up};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Auto,
    Warning,
    Light,
    Critical,
}

#[derive(Clone, Copy, Default)]
pub struct RunOptions {
    pub dry: bool,
    pub one: bool,
    pub mode: Mode,
    pub agent: Option<bool>,
}

#[derive(Clone, Copy)]
pub struct Run<'a> {
    pub dry: Option<&'a Dry>,
    pub options: RunOptions,
}

impl RunOptions {
    pub fn mode_at(self, bytes: u64, config: &Config) -> Option<Mode> {
        if bytes >= config.space_limit_warning {
            return None;
        }
        match self.mode {
            Mode::Warning => Some(Mode::Warning),
            Mode::Auto if bytes >= config.space_limit_light => Some(Mode::Warning),
            _ if bytes >= config.space_limit_light => None,
            Mode::Auto if bytes <= config.space_limit_emergency => Some(Mode::Critical),
            Mode::Auto => Some(Mode::Light),
            mode => Some(mode),
        }
    }

    pub fn asks_agent(self, mode: Mode) -> bool {
        self.agent.unwrap_or(mode == Mode::Light)
    }
}
