use super::{Candidate, Item, Session, Valuation, valuation};

/// The valuation a candidate takes from its nearest successful registration.
pub struct Effective {
    pub source: Option<(usize, Valuation)>,
    pub failures: Vec<(usize, String)>,
}

impl Effective {
    pub fn describe(&self, items: &[Item]) -> String {
        let source = self.source.as_ref();
        let source = source.map(|(i, v)| (items[*i].path.as_path(), v));
        valuation::describe(source)
    }

    /// The valuation in force: a missing one is UNKNOWN permanent loss.
    pub fn valuation(&self) -> Valuation {
        let source = self.source.as_ref().map(|(_, v)| v.clone());
        source.unwrap_or_else(Valuation::unknown)
    }
}

impl Session<'_> {
    /// Skip registrations without a valuation, including failed ones,
    /// to the nearest valued ancestor.
    pub fn effective(&mut self, candidate: &Candidate) -> Effective {
        let mut failures = Vec::new();
        for &index in &candidate.chain {
            match self.outcome(index) {
                Ok(Some(valuation)) => {
                    let source = Some((index, valuation));
                    return Effective { source, failures };
                }
                Ok(None) => {}
                Err(reason) => failures.push((index, reason)),
            }
        }
        let source = None;
        Effective { source, failures }
    }
}
