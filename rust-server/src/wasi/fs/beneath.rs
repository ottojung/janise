use super::State;
use super::errno::{INVAL, from_io};
use std::ffi::CString;
use std::fs::File;
use std::os::fd::{AsRawFd, FromRawFd};

const CREATE_EXCLUSIVE_TRUNCATE: i32 = 1 | 4 | 8;
const APPEND: i32 = 1;
const RIGHT_FD_WRITE: i64 = 1 << 6;

/// Whether a path_open request could create, truncate or write.
pub fn writes(oflags: i32, rights: i64, fdflags: i32) -> bool {
    oflags & CREATE_EXCLUSIVE_TRUNCATE != 0 || rights & RIGHT_FD_WRITE != 0 || fdflags & APPEND != 0
}

/// The kernel's `struct open_how` for openat2(2).
#[repr(C)]
struct How {
    flags: u64,
    mode: u64,
    resolve: u64,
}

/// Open `path` relative to the directory `dir` with openat2(2), letting the
/// kernel refuse absolute paths, `..` and symlinks that leave `dir`.
pub fn beneath(dir: &File, path: &[u8], flags: i32) -> Result<File, i32> {
    let path = CString::new(path).map_err(|_| INVAL)?;
    let how = How {
        flags: (flags | libc::O_CLOEXEC) as u64,
        mode: 0,
        resolve: libc::RESOLVE_BENEATH | libc::RESOLVE_NO_MAGICLINKS,
    };
    let size = std::mem::size_of::<How>();
    // SAFETY: valid descriptor, NUL-terminated path and a live open_how.
    let fd = unsafe {
        libc::syscall(
            libc::SYS_openat2,
            dir.as_raw_fd(),
            path.as_ptr(),
            &how,
            size,
        )
    };
    if fd < 0 {
        return Err(from_io(std::io::Error::last_os_error()));
    }
    // SAFETY: openat2 returned a fresh descriptor that nothing else owns.
    Ok(unsafe { File::from_raw_fd(fd as i32) })
}

/// Metadata of `path` beneath directory `fd`, of the link itself unless `follow`.
pub fn stat(
    state: &mut State,
    fd: i32,
    path: &[u8],
    follow: bool,
) -> Result<std::fs::Metadata, i32> {
    let nofollow = if follow { 0 } else { libc::O_NOFOLLOW };
    let file = beneath(state.dir(fd)?, path, libc::O_PATH | nofollow)?;
    file.metadata().map_err(from_io)
}
