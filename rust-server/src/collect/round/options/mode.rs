use super::{Config, RunOptions};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Auto,
    Warning,
    Light,
    Critical,
}

impl RunOptions {
    pub fn mode_at(self, bytes: u64, config: &Config) -> Option<Mode> {
        if self.interactive && self.mode == Mode::Critical {
            return Some(Mode::Critical);
        }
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
