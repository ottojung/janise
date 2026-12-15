use super::{Candidate, Session, coordinate};

impl Session<'_> {
    pub fn allowed(&self, candidate: &Candidate) -> bool {
        if self.excluded.paths.is_empty() && self.excluded.batches.is_empty() {
            return true;
        }
        coordinate(&candidate.path, self.excluded.mounts).is_some_and(|(pool, path)| {
            !self.excluded.batches.contains(&(pool, path.clone()))
                && !self.excluded.paths.iter().any(|(id, excluded)| {
                    *id == pool
                        && (path.starts_with(excluded)
                            || (candidate.path != candidate.mount && excluded.starts_with(&path)))
                })
        })
    }
}
