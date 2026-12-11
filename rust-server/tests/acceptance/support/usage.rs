use std::path::Path;

/// Bytes of the files under `path`, ignoring directory sizes.
pub fn used(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::read_dir(path)
            .unwrap()
            .flatten()
            .map(|e| used(&e.path()))
            .sum(),
        Ok(meta) => meta.len(),
        Err(_) => 0,
    }
}
