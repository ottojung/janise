mod recent;
use super::{Candidate, Mount, Session, coordinate, registry};
use std::{collections::HashSet, path::PathBuf};

#[derive(Default)]
pub(super) struct Excluded<'a> {
    mounts: &'a [Mount],
    paths: Vec<(u64, PathBuf)>,
}

impl<'a> Session<'a> {
    pub fn interactive(mut self, enabled: bool) -> Self {
        self.interactive = enabled;
        self
    }
    /// A concrete target, its aliases, and overlapping regions cannot be
    /// moved again in the same sweep or while an earlier generation is held.
    pub fn restrict(mut self, mounts: &'a [Mount], attempted: &HashSet<PathBuf>) -> Self {
        self.excluded = Excluded {
            mounts,
            paths: attempted
                .iter()
                .chain(self.bins.staged.iter().map(|e| &e.receipt.original))
                .filter_map(|p| coordinate(p, mounts))
                .collect(),
        };
        self
    }

    pub(super) fn covered_by_exclusion(&self, candidate: &Candidate) -> bool {
        coordinate(&candidate.path, self.excluded.mounts).is_some_and(|(pool, path)| {
            self.excluded
                .paths
                .iter()
                .any(|(id, excluded)| *id == pool && path.starts_with(excluded))
        })
    }

    pub fn allowed(&self, candidate: &Candidate) -> bool {
        if self.excluded.paths.is_empty() {
            return true;
        }
        coordinate(&candidate.path, self.excluded.mounts).is_some_and(|(pool, path)| {
            !self.excluded.paths.iter().any(|(id, excluded)| {
                *id == pool && (path.starts_with(excluded) || excluded.starts_with(&path))
            })
        })
    }
}
