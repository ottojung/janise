mod exhaust;
mod notify;
mod outcome;
mod warn;

use super::{Candidate, Config, Item, Raw, Valuation, World, encode, hooks, valuation};
use std::collections::HashMap;

/// One decision iteration: each registration is evaluated at most once.
pub struct Session<'a> {
    pub world: &'a dyn World,
    pub config: &'a Config,
    pub items: &'a [Item],
    outcomes: HashMap<usize, Result<Valuation, String>>,
}

/// The valuation a candidate takes from its nearest successful registration.
pub struct Effective {
    pub source: Option<(usize, Valuation)>,
    pub failures: Vec<(usize, String)>,
}

impl Effective {
    pub fn describe(&self, items: &[Item]) -> String {
        let source = self.source.as_ref();
        let source = source.map(|(i, v)| (items[*i].path.as_path(), v));
        valuation::describe(source, self.failures.len())
    }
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

    /// Fall through failed valuations to the nearest successful ancestor.
    pub fn effective(&mut self, candidate: &Candidate) -> Effective {
        let mut failures = Vec::new();
        for &index in &candidate.chain {
            match self.outcome(index) {
                Ok(valuation) => {
                    let source = Some((index, valuation));
                    return Effective { source, failures };
                }
                Err(reason) => failures.push((index, reason)),
            }
        }
        let source = None;
        Effective { source, failures }
    }
}
