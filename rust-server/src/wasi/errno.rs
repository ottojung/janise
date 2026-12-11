//! WASI preview 1 error numbers used by Janise's read-only host.

pub const ACCES: i32 = 2;
pub const BADF: i32 = 8;
pub const EXIST: i32 = 20;
pub const FAULT: i32 = 21;
pub const INVAL: i32 = 28;
pub const IO: i32 = 29;
pub const ISDIR: i32 = 31;
pub const LOOP: i32 = 32;
pub const NOENT: i32 = 44;
pub const NOSYS: i32 = 52;
pub const NOTDIR: i32 = 54;
pub const ROFS: i32 = 69;
pub const SPIPE: i32 = 70;
pub const NOTCAPABLE: i32 = 76;

pub fn from_io(error: std::io::Error) -> i32 {
    match error.raw_os_error() {
        Some(libc::EACCES) | Some(libc::EPERM) => ACCES,
        Some(libc::EEXIST) => EXIST,
        Some(libc::EINVAL) => INVAL,
        Some(libc::EISDIR) => ISDIR,
        Some(libc::ELOOP) => LOOP,
        Some(libc::ENOENT) => NOENT,
        Some(libc::ENOTDIR) => NOTDIR,
        Some(libc::EXDEV) => NOTCAPABLE,
        _ => IO,
    }
}

/// Convert a host call result to the errno WASI returns.
pub fn code(result: Result<(), i32>) -> i32 {
    result.err().unwrap_or(0)
}
