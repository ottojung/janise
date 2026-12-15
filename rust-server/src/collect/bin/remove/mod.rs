use super::mount_id;
mod writable;
use std::path::Path;
use writable::make_removable;

/// Remove a moved entry from the bin, recursively for a directory,
/// without ever crossing into another filesystem.
pub fn remove(path: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    let mount = mount_id(path)?;
    if path
        .parent()
        .is_some_and(|p| mount_id(p).ok() != Some(mount))
    {
        return Err(std::io::Error::other("refusing to remove a mount point"));
    }
    match meta.is_dir() {
        true => remove_dir(path, mount),
        false => std::fs::remove_file(path),
    }
}

fn remove_dir(directory: &Path, mount: u64) -> std::io::Result<()> {
    make_removable(directory)?;
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();
        let meta = std::fs::symlink_metadata(&path)?;
        if mount_id(&path)? != mount {
            return Err(std::io::Error::other(format!(
                "{} is on another mount; leaving it alone",
                path.display()
            )));
        }
        match meta.is_dir() {
            true => remove_dir(&path, mount)?,
            false => std::fs::remove_file(&path)?,
        }
    }
    std::fs::remove_dir(directory)
}
