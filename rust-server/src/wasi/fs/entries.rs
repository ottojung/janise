use super::beneath::beneath;
use super::errno::IO;
use std::ffi::{CStr, OsStr, OsString};
use std::fs::File;
use std::os::fd::IntoRawFd;
use std::os::unix::ffi::OsStrExt;

/// Name, inode and WASI file type of each entry of `dir`, read through a
/// fresh descriptor for the directory itself.
pub fn entries(dir: &File) -> Result<Vec<(OsString, u64, u8)>, i32> {
    let fd = beneath(dir, b".", libc::O_RDONLY | libc::O_DIRECTORY)?.into_raw_fd();
    // SAFETY: fdopendir takes ownership of `fd` and closedir releases both.
    let stream = unsafe { libc::fdopendir(fd) };
    if stream.is_null() {
        // SAFETY: `fd` is still ours when fdopendir fails.
        unsafe { libc::close(fd) };
        return Err(IO);
    }
    let mut entries = Vec::new();
    // SAFETY: each non-null dirent stays valid until the next readdir.
    while let Some(entry) = unsafe { libc::readdir(stream).as_ref() } {
        let name = unsafe { CStr::from_ptr(entry.d_name.as_ptr()) }.to_bytes();
        if name != b"." && name != b".." {
            entries.push((
                OsStr::from_bytes(name).into(),
                entry.d_ino,
                kind(entry.d_type),
            ));
        }
    }
    // SAFETY: `stream` came from fdopendir and is closed once.
    unsafe { libc::closedir(stream) };
    Ok(entries)
}

fn kind(dtype: u8) -> u8 {
    let kinds = [(libc::DT_BLK, 1), (libc::DT_CHR, 2), (libc::DT_DIR, 3)];
    let more = [(libc::DT_REG, 4), (libc::DT_SOCK, 6), (libc::DT_LNK, 7)];
    kinds
        .iter()
        .chain(&more)
        .find(|k| k.0 == dtype)
        .map_or(0, |k| k.1)
}
