mod child;
mod describe;
mod parse;

use super::config::Config;
use super::hooks::{Invocation, run as run_process};
use super::registry::encode;
pub use child::{EXHAUSTED_EXIT, Raw, run};
pub use describe::{describe, urgency};
pub use parse::parse;

/// Expected residual harm after practical recovery, in ascending order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loss {
    None,
    Minor,
    Major,
    Critical,
    Unknown,
}

impl Loss {
    pub fn name(self) -> &'static str {
        ["NONE", "MINOR", "MAJOR", "CRITICAL", "UNKNOWN"][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finite {
    pub recovery_seconds: Option<f64>,
    pub permanent_loss: Loss,
    pub text: Option<String>,
    pub why_so_much_space: Option<String>,
}

/// A successful valuation's answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Valuation {
    Infinite { text: Option<String> },
    Finite(Finite),
}
