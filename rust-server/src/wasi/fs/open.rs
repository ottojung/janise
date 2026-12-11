use super::errno::{ROFS, code, from_io};
use super::mem::{Ctx, read, write, write_u32};
use super::resolve::{open, resolve, writes};
use super::{MODULE, State};
use std::os::unix::ffi::OsStrExt;
use wasmi::{Error, Linker};

const DIRECTORY: i32 = 2;

/// Opening for reading and reading links. Anything that could write fails.
pub fn link(linker: &mut Linker<State>) -> Result<(), Error> {
    linker.func_wrap(
        MODULE,
        "path_open",
        |mut c: Ctx,
         fd: i32,
         flags: i32,
         at: i32,
         n: i32,
         oflags: i32,
         rights: i64,
         _: i64,
         fdflags: i32,
         out: i32|
         -> i32 {
            if writes(oflags, rights, fdflags) {
                return ROFS;
            }
            let path = read(&c, at, n).and_then(|p| resolve(c.data_mut(), fd, &p));
            let handle = path.and_then(|p| open(p, flags & 1 != 0, oflags & DIRECTORY != 0));
            code(handle.and_then(|h| {
                let fd = c.data_mut().insert(h);
                write_u32(&mut c, out, fd as u32)
            }))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "path_readlink",
        |mut c: Ctx, fd: i32, at: i32, n: i32, buf: i32, size: i32, out: i32| {
            let path = read(&c, at, n).and_then(|p| resolve(c.data_mut(), fd, &p));
            let target = path.and_then(|p| std::fs::read_link(p).map_err(from_io));
            code(target.and_then(|target| {
                let bytes = target.as_os_str().as_bytes();
                let bytes = &bytes[..bytes.len().min(size as u32 as usize)];
                write(&mut c, buf, bytes).and(write_u32(&mut c, out, bytes.len() as u32))
            }))
        },
    )?;
    Ok(())
}
