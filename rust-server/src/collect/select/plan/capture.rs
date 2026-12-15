use super::{Candidate, Hint, Plan, Session};

impl Plan {
    pub fn set(
        &mut self,
        session: &mut Session,
        candidates: &[Candidate],
        indices: Vec<usize>,
        advisor: bool,
    ) {
        self.advisor = advisor;
        self.queue = indices
            .into_iter()
            .map(|index| {
                let candidate = &candidates[index];
                Hint {
                    path: candidate.path.clone(),
                    store: candidate
                        .registration
                        .map(|i| session.items[i].store.clone()),
                    value: session.effective(candidate).valuation(),
                }
            })
            .collect();
    }
}
