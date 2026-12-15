use super::{Candidate, Session, coordinate, registry};

impl Session<'_> {
    /// A recent move is evidence of possible regeneration, not an absolute veto.
    /// Count overlapping original paths on the same filesystem, including aliases.
    pub fn recent(&self, candidate: &Candidate) -> usize {
        let cutoff = registry::retention::now()
            .saturating_sub((self.config.wake_up_interval.as_secs().saturating_mul(12)) as i64);
        let Some((pool, path)) = coordinate(&candidate.path, self.excluded.mounts) else {
            return 0;
        };
        self.bins
            .history
            .iter()
            .filter(|event| event.staged_at >= cutoff)
            .filter_map(|event| coordinate(&event.original, self.excluded.mounts))
            .filter(|(id, old)| *id == pool && (path.starts_with(old) || old.starts_with(&path)))
            .count()
            .min(7)
    }
}
