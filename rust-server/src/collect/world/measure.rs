use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

/// Bytes available to unprivileged users on the filesystem containing `root`.
pub fn available(root: &Path) -> std::io::Result<u64> {
    let path = CString::new(root.as_os_str().as_bytes())?;
    // SAFETY: statvfs fills a zeroed plain-data struct from a valid C string.
    let mut stat: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(path.as_ptr(), &mut stat) } != 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(stat.f_bavail.saturating_mul(stat.f_frsize))
}

/// Apparent size of a subtree, without following symlinks or leaving its filesystem.
pub fn size(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => {
            let _progress = super::progress("measuring directory size for", path);
            meta.len() + walk(path, meta.dev())
        }
        Ok(meta) => meta.len(),
        Err(_) => 0,
    }
}

fn walk(directory: &Path, device: u64) -> u64 {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        match entry.metadata() {
            Ok(meta) if meta.dev() != device => {}
            Ok(meta) if meta.is_dir() => total += meta.len() + walk(&entry.path(), device),
            Ok(meta) => total += meta.len(),
            Err(_) => {}
        }
    }
    total
}
