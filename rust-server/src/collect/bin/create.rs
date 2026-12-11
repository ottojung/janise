use super::Bins;
use super::identify::forget;
use super::registry;
use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

impl Bins {
    /// Create a fresh bin in `directory` named after `base` (then
    /// `base-1`, `base-2`, ...), recording it in SQLite before creating
    /// the directory. A pre-existing directory is never adopted.
    pub(super) fn create(
        &mut self,
        registry_path: &Path,
        directory: &Path,
        base: &[u8],
    ) -> Option<PathBuf> {
        for index in 0_u64.. {
            let mut name = OsString::from_vec(base.to_vec());
            if index > 0 {
                name.push(format!("-{index}"));
            }
            let path = directory.join(&name);
            if self.recorded.contains_key(&path) || std::fs::symlink_metadata(&path).is_ok() {
                continue;
            }
            if let Err(e) = registry::record_bin(registry_path, &path) {
                eprintln!("janise: cannot record bin {}: {e}", path.display());
                return None;
            }
            self.recorded.insert(path.clone(), None);
            match std::fs::create_dir(&path) {
                Ok(()) => return self.identify(registry_path, path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    if forget(registry_path, &path) {
                        self.recorded.remove(&path);
                    }
                    continue;
                }
                Err(e) => {
                    if forget(registry_path, &path) {
                        self.recorded.remove(&path);
                    }
                    eprintln!("janise: cannot create bin {}: {e}", path.display());
                    return None;
                }
            }
        }
        unreachable!()
    }
}
