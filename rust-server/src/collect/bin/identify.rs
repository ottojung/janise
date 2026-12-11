use super::{Bins, registry};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

impl Bins {
    pub(super) fn identify(&mut self, registry_path: &Path, path: PathBuf) -> Option<PathBuf> {
        let identity = std::fs::symlink_metadata(&path)
            .map(|m| (m.dev(), m.ino()))
            .ok()
            .and_then(|id| {
                registry::identify_bin(registry_path, &path, id)
                    .map(|()| id)
                    .ok()
            });
        match identity {
            Some(id) => {
                self.recorded.insert(path.clone(), Some(id));
                Some(path)
            }
            None => {
                eprintln!(
                    "janise: created bin {} but cannot record its identity",
                    path.display()
                );
                match std::fs::remove_dir(&path) {
                    Ok(()) => {
                        if forget(registry_path, &path) {
                            self.recorded.remove(&path);
                        }
                    }
                    Err(_) => drop(self.recorded.insert(path, None)),
                }
                None
            }
        }
    }
}

pub(super) fn forget(registry_path: &Path, path: &Path) -> bool {
    registry::forget_bin(registry_path, path)
        .inspect_err(|e| eprintln!("janise: {e}"))
        .is_ok()
}
