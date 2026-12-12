use super::assess::{BinState, assess};
use super::{Bins, Candidate, Mount, PREFIX, registry};
use std::path::{Path, PathBuf};

impl Bins {
    /// Prepare a bin only after the operator approves an interactive action.
    pub fn prepare_interactive(&mut self, registry_path: &Path, mount: &Path, mounts: &[Mount]) {
        if self.mounts.contains_key(mount) {
            return;
        }
        let owned = self
            .recorded
            .iter()
            .filter(|(path, id)| {
                path.parent() == Some(mount)
                    && matches!(assess(path, **id, mounts), BinState::Owned)
            })
            .map(|(path, _)| path)
            .min()
            .cloned();
        if let Some(bin) = owned.or_else(|| self.create(registry_path, mount, PREFIX.as_bytes())) {
            self.mounts.insert(mount.to_path_buf(), bin);
        }
    }

    /// The bin a deletion of `candidate` must rename into: its mount's
    /// bin, or a dedicated sibling bin in the candidate's parent when the
    /// mount bin is unavailable. `None` means skip this deletion.
    pub fn for_candidate(
        &mut self,
        candidate: &Candidate,
        registry_path: &Path,
    ) -> Option<PathBuf> {
        if let Some(bin) = self.mounts.get(&candidate.mount) {
            return Some(bin.clone());
        }
        if candidate.path == candidate.mount {
            return None;
        }
        let parent = candidate.path.parent()?;
        if let Some(bin) = self.parents.get(parent) {
            return Some(bin.clone());
        }
        let Some(bin) = self.create(registry_path, parent, super::PREFIX.as_bytes()) else {
            eprintln!(
                "janise: cannot delete {}: no bin on its filesystem",
                registry::encode(&candidate.path)
            );
            return None;
        };
        self.parents.insert(parent.to_path_buf(), bin.clone());
        Some(bin)
    }
}
