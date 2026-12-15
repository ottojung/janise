use super::{Moved, NOTICE_FILE, Path, PathBuf, Receipt, io, move_from, move_with_receipt};
use std::{collections::HashSet, fs::File, os::unix::fs::MetadataExt};

pub(super) fn relocate(
    path: &Path,
    saved: &File,
    bin: &Path,
    protected: &HashSet<PathBuf>,
    allowed: Option<&HashSet<PathBuf>>,
    receipt: &Receipt,
) -> io::Result<Vec<Moved>> {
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
        let receipt = Receipt {
            original: child,
            ..receipt.clone()
        };
        if let Ok(moved_entry) = move_with_receipt(bin, &receipt, |moved| {
            move_from(saved, &entry.file_name(), moved)
        }) {
            moved.push(Moved {
                original: receipt.original,
                payload: moved_entry,
            });
        }
    }
    Ok(moved)
}
