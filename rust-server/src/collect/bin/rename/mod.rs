mod directory;
mod eligible;
mod fallback;
mod moved;
mod relocate;
#[cfg(test)]
mod tests;

use super::Session;
use super::{Candidate, NOTICE_FILE, Receipt, discover_entries, move_with_receipt};
pub use directory::directory;
pub use eligible::mount_children;
pub use fallback::transfer;
pub use moved::{Moved, Transfer};
use relocate::relocate;
use std::ffi::{CString, OsStr};
use std::fs::File;
use std::io;
use std::os::{fd::AsRawFd, unix::ffi::OsStrExt};
use std::path::{Path, PathBuf};

/// Rename a proposed descendant relative to a symlink-free parent descriptor.
pub fn move_in(candidate: &Candidate, bin: &Path, receipt: &Receipt) -> io::Result<PathBuf> {
    let path = &candidate.path;
    if !candidate.proposed {
        return move_with_receipt(bin, receipt, |moved| std::fs::rename(path, moved));
    }
    let parent = path
        .parent()
        .ok_or_else(|| io::Error::other("target has no parent"))?;
    let source = directory(parent)?;
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("target has no name"))?;
    move_with_receipt(bin, receipt, |moved| move_from(&source, name, moved))
}
fn move_from(source: &File, name: &OsStr, moved: &Path) -> io::Result<()> {
    let target = CString::new(name.as_bytes())?;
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
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
