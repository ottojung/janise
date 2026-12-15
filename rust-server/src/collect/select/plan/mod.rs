mod capture;
mod validate;
use super::{Candidate, Session, Valuation, cleared, estimate};
use std::{collections::VecDeque, path::PathBuf};

#[derive(Default)]
pub struct Plan {
    advisor: bool,
    queue: VecDeque<Hint>,
}
struct Hint {
    path: PathBuf,
    store: Option<PathBuf>,
    value: Valuation,
}

impl Plan {
    pub fn clear(&mut self) {
        self.queue.clear();
    }

    pub fn next(
        &mut self,
        session: &mut Session,
        candidates: &mut [Candidate],
        goal: u64,
        advisor: bool,
    ) -> Option<usize> {
        if self.advisor != advisor {
            self.queue.clear();
        }
        while let Some(hint) = self.queue.pop_front() {
            match validate::check(&hint, session, candidates, goal, advisor) {
                validate::Checked::Ready(index) => return Some(index),
                validate::Checked::Gone => {}
                validate::Checked::Changed => {
                    self.queue.clear();
                    return None;
                }
            }
        }
        None
    }
}
