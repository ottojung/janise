use std::ffi::CString;
use std::fs::File;
use std::io;
use std::os::{fd::FromRawFd, unix::ffi::OsStrExt};
use std::path::Path;

pub fn directory(path: &Path) -> io::Result<File> {
    const NO_SYMLINKS: u64 = 0x04;
    let path = CString::new(path.as_os_str().as_bytes())?;
    let how = [
        (libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC) as u64,
        0,
        NO_SYMLINKS,
    ];
    // SAFETY: openat2 receives a NUL-terminated path and a correctly sized open_how.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            libc::AT_FDCWD,
            path.as_ptr(),
            how.as_ptr(),
            std::mem::size_of_val(&how),
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the syscall returned a fresh owned descriptor.
    Ok(unsafe { File::from_raw_fd(fd as i32) })
}
