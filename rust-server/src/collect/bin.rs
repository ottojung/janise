use super::registry::store::random;
use std::path::{Path, PathBuf};

/// Create the bin when missing and remove anything left in it.
pub fn clean(bin: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(bin)?;
    for entry in std::fs::read_dir(bin)? {
        let path = entry?.path();
        if let Err(e) = remove(&path) {
            eprintln!("janise: cannot remove {} from the bin: {e}", path.display());
        }
    }
    Ok(())
}

/// Atomically move an item out of its path into the bin.
pub fn move_in(path: &Path, bin: &Path) -> std::io::Result<PathBuf> {
    let moved = bin.join(format!("{:016x}", random()));
    std::fs::rename(path, &moved).map(|()| moved)
}

/// Remove a moved entry from the bin, recursively for a directory.
pub fn remove(path: &Path) -> std::io::Result<()> {
    match std::fs::symlink_metadata(path)?.is_dir() {
        true => std::fs::remove_dir_all(path),
        false => std::fs::remove_file(path),
    }
}
