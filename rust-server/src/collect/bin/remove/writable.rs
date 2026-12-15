use std::fs::{OpenOptions, Permissions};
use std::os::fd::AsRawFd;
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
        .custom_flags(libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(path)?;
    let current = dir.metadata()?;
    if (current.dev(), current.ino()) != (meta.dev(), meta.ino()) {
        return Err(std::io::Error::other("bin directory changed"));
    }
    // O_PATH can open an owner-owned directory even when its mode is 000.
    // The proc descriptor refers to the verified inode, not a replaceable path.
    std::fs::set_permissions(
        format!("/proc/self/fd/{}", dir.as_raw_fd()),
        Permissions::from_mode(current.mode() | 0o700),
    )
}

#[test]
fn owner_can_reopen_a_directory_with_no_permissions() {
    let path = std::env::temp_dir().join(format!("janise-bin-permissions-{}", std::process::id()));
    std::fs::create_dir(&path).unwrap();
    std::fs::set_permissions(&path, Permissions::from_mode(0o0)).unwrap();
    let result = make_removable(&path);
    let mode = std::fs::metadata(&path).unwrap().mode() & 0o700;
    std::fs::remove_dir(&path).unwrap();
    result.unwrap();
    assert_eq!(mode, 0o700);
}
