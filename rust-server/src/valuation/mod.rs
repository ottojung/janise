mod check;
mod child;
mod describe;
mod execute;
mod loss;
pub use loss::Loss;
mod parse;
mod target;

use super::collect::available;
use super::config::Config;
use super::hooks::{Invocation, run as run_process};
use super::registry::{decode, encode};
use super::wasi;
pub use check::{check, interpret, interpret_with_limit};
pub use child::{EXHAUSTED_EXIT, Raw, run, run_with_settings};
pub use describe::{describe, urgency};
pub use execute::Execution;
pub use parse::parse;
use std::path::{Path, PathBuf};
pub use target::Target;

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
