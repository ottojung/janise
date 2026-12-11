mod effective;
mod failure;
mod notify;
mod outcome;
mod warn;

use super::{Candidate, Config, Item, Valuation, World, encode, hooks, valuation};
pub use effective::Effective;
use std::collections::HashMap;

/// One decision iteration: each registration is evaluated at most once.
pub struct Session<'a> {
    pub world: &'a dyn World,
    pub config: &'a Config,
    pub items: &'a [Item],
    outcomes: HashMap<usize, Result<Option<Valuation>, String>>,
}

impl<'a> Session<'a> {
    pub fn new(world: &'a dyn World, config: &'a Config, items: &'a [Item]) -> Self {
        let outcomes = HashMap::new();
        Session {
            world,
            config,
            items,
            outcomes,
        }
    }
}
