use super::beneath::beneath;
use super::errno::from_io;
use super::{Handle, State};
use std::os::fd::AsRawFd;

const DIRECTORY: i32 = 2;

/// The target of the symlink at `path` beneath directory `fd`.
pub fn readlink(state: &mut State, fd: i32, path: &[u8]) -> Result<Vec<u8>, i32> {
    let flags = libc::O_PATH | libc::O_NOFOLLOW;
    let link = beneath(state.dir(fd)?, path, flags)?;
    let mut target = vec![0u8; libc::PATH_MAX as usize];
    // SAFETY: an empty path reads the link that the O_PATH descriptor names,
    // into a buffer of the length given.
    let length = unsafe {
        libc::readlinkat(
            link.as_raw_fd(),
            c"".as_ptr(),
            target.as_mut_ptr().cast(),
            target.len(),
        )
    };
    if length < 0 {
        return Err(from_io(std::io::Error::last_os_error()));
    }
    target.truncate(length as usize);
    Ok(target)
}

/// Open read-only beneath directory `fd`; directories become directory handles.
pub fn open(
    state: &mut State,
    fd: i32,
    path: &[u8],
    flags: i32,
    oflags: i32,
) -> Result<Handle, i32> {
    let nofollow = if flags & 1 == 0 { libc::O_NOFOLLOW } else { 0 };
    let directory = if oflags & DIRECTORY != 0 {
        libc::O_DIRECTORY
    } else {
        0
    };
    let file = beneath(state.dir(fd)?, path, libc::O_RDONLY | nofollow | directory)?;
    match file.metadata().map_err(from_io)?.is_dir() {
        true => Ok(Handle::Dir(file)),
        false => Ok(Handle::File(file)),
    }
}
