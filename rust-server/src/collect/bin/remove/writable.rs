use std::fs::{OpenOptions, Permissions};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::Path;

/// Only permanently purged bin directories may be made writable.
pub(super) fn make_removable(path: &Path) -> std::io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.mode() & 0o700 == 0o700 {
        return Ok(());
    }
    let dir = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(path)?;
    let current = dir.metadata()?;
    if (current.dev(), current.ino()) != (meta.dev(), meta.ino()) {
        return Err(std::io::Error::other("bin directory changed"));
    }
    dir.set_permissions(Permissions::from_mode(current.mode() | 0o700))
}
