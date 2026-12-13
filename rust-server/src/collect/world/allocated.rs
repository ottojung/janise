use std::{fs, os::unix::fs::MetadataExt, path::Path};

/// Do not credit sparse holes or multiply linked files: purging this payload
/// need not free any blocks that another name still references.
pub fn bytes(path: &Path) -> u64 {
    let Ok(mount) = super::mount_id(path) else {
        return 0;
    };
    let _progress = path
        .is_dir()
        .then(|| super::progress("measuring allocated bin bytes for", path));
    let mut pending = vec![path.to_path_buf()];
    let mut total = 0_u64;
    while let Some(path) = pending.pop() {
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if super::mount_id(&path).ok() != Some(mount) {
            continue;
        }
        if meta.is_dir() {
            let Ok(entries) = fs::read_dir(&path) else {
                continue;
            };
            pending.extend(entries.flatten().map(|e| e.path()));
        } else if meta.nlink() != 1 {
            continue;
        }
        total = total.saturating_add(meta.blocks().saturating_mul(512));
    }
    total
}
