use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::path::Path;

/// An advisory `flock` held until dropped.
pub struct Lock {
    _file: File,
}

/// Block until the exclusive lock on `path` is held.
pub fn exclusive(path: &Path) -> Result<Lock, String> {
    acquire(path, libc::LOCK_EX)?.ok_or_else(|| "lock unavailable".into())
}

/// Take the exclusive lock on `path` unless another process holds it.
pub fn try_exclusive(path: &Path) -> Result<Option<Lock>, String> {
    acquire(path, libc::LOCK_EX | libc::LOCK_NB)
}

fn acquire(path: &Path, operation: i32) -> Result<Option<Lock>, String> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(path)
        .map_err(|e| format!("cannot open lock {}: {e}", path.display()))?;
    // SAFETY: flock only reads the descriptor, which `file` keeps open.
    if unsafe { libc::flock(file.as_raw_fd(), operation) } == 0 {
        return Ok(Some(Lock { _file: file }));
    }
    let error = std::io::Error::last_os_error();
    match error.kind() {
        std::io::ErrorKind::WouldBlock => Ok(None),
        _ => Err(format!("cannot lock {}: {error}", path.display())),
    }
}
