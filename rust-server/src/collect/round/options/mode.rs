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
    /// Only real space triggers automatic permanent deletion. Bin space is
    /// credited when deciding whether more ordinary data needs to be staged.
    pub fn mode_at(self, actual: u64, effective: u64, config: &Config) -> Option<Mode> {
        if self.interactive && self.mode == Mode::Critical {
            return Some(Mode::Critical);
        }
        if actual <= config.space_limit_emergency
            && matches!(self.mode, Mode::Auto | Mode::Critical)
        {
            return Some(Mode::Critical);
        }
        if effective >= config.space_limit_warning {
            return None;
        }
        match self.mode {
            Mode::Warning => Some(Mode::Warning),
            Mode::Auto if effective >= config.space_limit_light => Some(Mode::Warning),
            _ if effective >= config.space_limit_light => None,
            _ => Some(Mode::Light),
        }
    }

    pub fn asks_agent(self, mode: Mode) -> bool {
        self.agent
            .unwrap_or(mode == Mode::Light && self.mode != Mode::Critical)
    }
}
