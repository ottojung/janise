use super::{NOTICE_FILE, Path, PathBuf, io, move_from};
use std::{collections::HashSet, fs::File, os::unix::fs::MetadataExt};

pub(super) fn relocate(
    path: &Path,
    saved: &File,
    bin: &Path,
    protected: &HashSet<PathBuf>,
    allowed: Option<&HashSet<PathBuf>>,
) -> io::Result<Vec<PathBuf>> {
    let original = saved.metadata()?;
    let current = std::fs::symlink_metadata(path)?;
    if !current.is_dir() || current.ino() != original.ino() || current.dev() != original.dev() {
        return Err(io::Error::other("directory changed during rename"));
    }
    let mut moved = Vec::new();
    for entry in std::fs::read_dir(path)?.flatten() {
        let child = entry.path();
        if entry.file_name() == NOTICE_FILE
            || bin.starts_with(&child)
            || protected.iter().any(|p| p.starts_with(&child))
            || allowed.is_some_and(|set| !set.contains(&child))
        {
            continue;
        }
        if let Ok(moved_entry) = move_from(saved, &entry.file_name(), bin) {
            moved.push(moved_entry);
        }
    }
    Ok(moved)
}
