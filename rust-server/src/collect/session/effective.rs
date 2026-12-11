use super::{Candidate, Item, Session, Valuation, valuation};

/// The valuation of a candidate's nearest registration. Without a
/// registration, or when its valuation failed, the candidate is UNKNOWN.
pub struct Effective {
    pub registration: Option<usize>,
    pub valuation: Option<Valuation>,
    pub failure: Option<String>,
}

impl Effective {
    pub fn describe(&self, items: &[Item]) -> String {
        let registration = self.registration.map(|i| items[i].path.as_path());
        valuation::describe(registration, self.valuation.as_ref())
    }

    /// The valuation in force: a missing or failed one is UNKNOWN permanent loss.
    pub fn valuation(&self) -> Valuation {
        self.valuation.clone().unwrap_or_else(Valuation::unknown)
    }
}

impl Session<'_> {
    /// Value a candidate by its nearest registration alone, never an ancestor's.
    pub fn effective(&mut self, candidate: &Candidate) -> Effective {
        let registration = candidate.registration;
        let outcome = registration.map(|index| self.outcome(index));
        let (valuation, failure) = match outcome {
            None => (None, None),
            Some(Ok(valuation)) => (Some(valuation), None),
            Some(Err(reason)) => (None, Some(reason)),
        };
        Effective {
            registration,
            valuation,
            failure,
        }
    }
}
