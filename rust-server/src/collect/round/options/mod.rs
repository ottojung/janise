mod dispatch;
mod mode;
pub(in crate::collect) mod progress;
mod wake;

use super::act::Interactive;
use super::retain;
use super::{
    Bins, Config, Dry, Item, Mount, Paths, World, bin, collect, encode, forecast, load, measure,
    pool,
};
use bin::{initialize, recover};
use dispatch::run as round;
pub use mode::Mode;
pub use wake::{dry_run, run_wake, wake_up};

#[derive(Clone, Copy, Default)]
pub struct RunOptions {
    pub dry: bool,
    pub one: bool,
    pub interactive: bool,
    pub mode: Mode,
    pub agent: Option<bool>,
}

#[derive(Clone, Copy)]
pub struct Run<'a> {
    pub dry: Option<&'a Dry>,
    pub interactive: Option<&'a Interactive>,
    pub options: RunOptions,
}
