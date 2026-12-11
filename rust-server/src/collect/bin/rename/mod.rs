mod directory;

use super::{Candidate, registry};
use directory::directory;
use std::ffi::CString;
use std::io;
use std::os::{fd::AsRawFd, unix::ffi::OsStrExt};
use std::path::{Path, PathBuf};

/// Rename a proposed descendant relative to a symlink-free parent descriptor.
pub fn move_in(candidate: &Candidate, bin: &Path) -> io::Result<PathBuf> {
    let moved = bin.join(format!("{:016x}", registry::store::random()));
    let path = &candidate.path;
    if !candidate.proposed {
        return std::fs::rename(path, &moved).map(|()| moved);
    }
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("target has no parent"))?;
    let source = directory(parent)?;
    let target = CString::new(
        path.file_name()
            .ok_or_else(|| io::Error::other("target has no name"))?
            .as_bytes(),
    )?;
    let moved_name = CString::new(moved.as_os_str().as_bytes())?;
    // SAFETY: the descriptor and both names are valid for the duration of the call.
    let result = unsafe {
        libc::renameat(
            source.as_raw_fd(),
            target.as_ptr(),
            libc::AT_FDCWD,
            moved_name.as_ptr(),
        )
    };
    if result == 0 {
        Ok(moved)
    } else {
        Err(io::Error::last_os_error())
    }
}
