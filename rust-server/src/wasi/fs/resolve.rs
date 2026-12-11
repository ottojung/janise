use super::errno::{NOTCAPABLE, NOTDIR, from_io};
use super::{Handle, State};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Component, PathBuf};

const CREATE_EXCLUSIVE_TRUNCATE: i32 = 1 | 4 | 8;
const APPEND: i32 = 1;
const RIGHT_FD_WRITE: i64 = 1 << 6;

/// Whether a path_open request could create, truncate or write.
pub fn writes(oflags: i32, rights: i64, fdflags: i32) -> bool {
    oflags & CREATE_EXCLUSIVE_TRUNCATE != 0 || rights & RIGHT_FD_WRITE != 0 || fdflags & APPEND != 0
}

pub fn open(path: PathBuf, follow: bool, directory: bool) -> Result<Handle, i32> {
    let meta = match follow {
        true => std::fs::metadata(&path),
        false => std::fs::symlink_metadata(&path),
    };
    if meta.map_err(from_io)?.is_dir() {
        return Ok(Handle::Dir(path));
    }
    if directory {
        return Err(NOTDIR);
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    if !follow {
        options.custom_flags(libc::O_NOFOLLOW);
    }
    options.open(path).map(Handle::File).map_err(from_io)
}

/// Resolve a path relative to a directory descriptor, staying under root.
pub fn resolve(state: &mut State, fd: i32, path: &[u8]) -> Result<PathBuf, i32> {
    let base = state.dir(fd)?;
    let mut inside = base
        .strip_prefix(&state.root)
        .map_err(|_| NOTCAPABLE)?
        .to_path_buf();
    for component in std::path::Path::new(OsStr::from_bytes(path)).components() {
        match component {
            Component::Normal(name) => inside.push(name),
            Component::CurDir => {}
            Component::ParentDir if inside.pop() => {}
            _ => return Err(NOTCAPABLE),
        }
    }
    Ok(state.root.join(inside))
}
