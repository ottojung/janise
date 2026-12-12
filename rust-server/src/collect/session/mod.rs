mod covered;
mod dry;
mod effective;
mod failure;
mod notify;
mod outcome;
mod scope;
mod target;
mod warn;

use super::bin::Bins;
use super::{Candidate, Config, Item, Valuation, World, bin, encode, hooks, progress, valuation};
pub use dry::Dry;
pub use effective::Effective;
use std::collections::HashMap;

/// One decision iteration: each registration is evaluated at most once.
pub struct Session<'a> {
    pub world: &'a dyn World,
    pub config: &'a Config,
    pub items: &'a [Item],
    /// Set in a dry run, which reports warnings instead of delivering them.
    pub dry: Option<&'a Dry>,
    /// The automatic bins: recorded paths, per-mount and fallback bins.
    pub bins: &'a mut Bins,
    interactive: bool,
    outcomes: HashMap<usize, Result<Valuation, String>>,
}

impl<'a> Session<'a> {
    pub fn new(
        world: &'a dyn World,
        config: &'a Config,
        items: &'a [Item],
        dry: Option<&'a Dry>,
        bins: &'a mut Bins,
    ) -> Self {
        let outcomes = HashMap::new();
        Session {
            world,
            config,
            items,
            dry,
            bins,
            interactive: false,
            outcomes,
        }
    }
    pub fn interactive(mut self, enabled: bool) -> Self {
        self.interactive = enabled;
        self
    }
}
