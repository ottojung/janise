mod check;
mod child;
mod describe;
mod parse;
mod target;

use super::collect::available;
use super::config::Config;
use super::hooks::{Invocation, run as run_process};
use super::registry::{decode, encode};
pub use check::{check, interpret};
pub use child::{EXHAUSTED_EXIT, Raw, run};
pub use describe::{describe, urgency};
pub use parse::parse;
pub use target::Target;

/// Expected residual harm after practical recovery, in ascending order:
/// UNKNOWN is above NONE and below every known loss.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Loss {
    None,
    Unknown,
    Minor,
    Major,
    Critical,
}

impl Loss {
    pub fn name(self) -> &'static str {
        ["NONE", "UNKNOWN", "MINOR", "MAJOR", "CRITICAL"][self as usize]
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Finite {
    pub recovery_seconds: Option<f64>,
    pub permanent_loss: Loss,
    pub text: Option<String>,
    pub target: Target,
}

/// A successful valuation's answer.
#[derive(Clone, Debug, PartialEq)]
pub enum Valuation {
    Infinite { text: Option<String> },
    Finite(Finite),
}

impl Valuation {
    /// What an item has when no registration values it.
    pub fn unknown() -> Valuation {
        Valuation::Finite(Finite {
            recovery_seconds: None,
            permanent_loss: Loss::Unknown,
            text: None,
            target: Target::Whole,
        })
    }
}
