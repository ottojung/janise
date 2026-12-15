mod next;
use super::{mount_id, progress};
use next::next;
use std::{fs, os::unix::fs::MetadataExt, path::Path};

pub fn bytes(path: &Path) -> u64 {
    let _progress = path
        .is_dir()
        .then(|| progress("measuring allocated bin bytes for", path));
    estimate(path, u64::MAX, usize::MAX).0
}

/// A conservative allocated-byte estimate, stopped at a byte or entry budget.
/// The boolean says whether the traversal is finished or the byte goal met.
pub fn estimate(path: &Path, limit: u64, budget: usize) -> (u64, bool) {
    let Ok(mount) = mount_id(path) else {
        return (0, true);
    };
    let mut first = Some(path.to_path_buf());
    let mut dirs = Vec::new();
    let mut total = 0_u64;
    for _ in 0..budget {
        let Some(path) = first.take().or_else(|| next(&mut dirs)) else {
            return (total, true);
        };
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if mount_id(&path).ok() != Some(mount) {
            continue;
        }
        if meta.is_dir() {
            let Ok(entries) = fs::read_dir(&path) else {
                continue;
            };
            dirs.push(entries);
        } else if meta.nlink() != 1 {
            continue;
        }
        total = total.saturating_add(meta.blocks().saturating_mul(512));
        if total >= limit {
            return (limit, true);
        }
    }
    (total, false)
}
