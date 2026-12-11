use super::beneath::writes;
use super::errno::{ROFS, code};
use super::mem::{Ctx, read, write, write_u32};
use super::paths::{open, readlink};
use super::{MODULE, State};
use wasmi::{Error, Linker};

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
            let path = read(&c, at, n);
            let handle = path.and_then(|p| open(c.data_mut(), fd, &p, flags, oflags));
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
            let target = read(&c, at, n).and_then(|p| readlink(c.data_mut(), fd, &p));
            code(target.and_then(|target| {
                let bytes = &target[..target.len().min(size as u32 as usize)];
                write(&mut c, buf, bytes).and(write_u32(&mut c, out, bytes.len() as u32))
            }))
        },
    )?;
    Ok(())
}
