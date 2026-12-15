use super::{Candidate, Session, Valuation, valuation};
use std::path::Path;

impl Session<'_> {
    /// Narrow a discovery region, never enlarge it. Its boundaries were
    /// already checked against registrations, mounts, bins and aliases.
    pub fn target(&mut self, candidate: &Candidate) -> Option<Candidate> {
        if self.covered_by_exclusion(candidate) {
            return None;
        }
        let target = self.resolve(candidate)?;
        self.allowed(&target).then_some(target)
    }

    fn resolve(&mut self, candidate: &Candidate) -> Option<Candidate> {
        let Some(index) = candidate.registration else {
            return Some(candidate.clone());
        };
        let Ok(Valuation::Finite(value)) = self.outcome(index) else {
            return Some(candidate.clone());
        };
        let valuation::Target::Below(relative) = value.target else {
            return Some(candidate.clone());
        };
        let path = self.items[index].path.join(relative);
        let remainder = path.strip_prefix(&candidate.path).ok()?;
        let directory = directory_at(&candidate.path, remainder)?;
        Some(Candidate {
            path,
            directory,
            proposed: true,
            ..candidate.clone()
        })
    }
}

fn directory_at(region: &Path, remainder: &Path) -> Option<bool> {
    let mut path = region.to_path_buf();
    for segment in remainder.components() {
        if !std::fs::symlink_metadata(&path).ok()?.is_dir() {
            return None;
        }
        path.push(segment);
    }
    Some(std::fs::symlink_metadata(path).ok()?.is_dir())
}
