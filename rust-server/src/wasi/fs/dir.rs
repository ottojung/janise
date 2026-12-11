use super::errno::{BADF, code};
use super::listing::listing;
use super::mem::{Ctx, write, write_u32};
use super::{MODULE, State};
use std::os::unix::ffi::OsStrExt;
use wasmi::{Error, Linker};

/// The root preopen and directory listing.
pub fn link(linker: &mut Linker<State>) -> Result<(), Error> {
    linker.func_wrap(MODULE, "fd_prestat_get", |mut c: Ctx, fd: i32, out: i32| {
        let length = c.data().root.as_os_str().len() as u32;
        let prestat = [[0; 4], length.to_le_bytes()].concat();
        code(preopen(fd).and_then(|()| write(&mut c, out, &prestat)))
    })?;
    linker.func_wrap(
        MODULE,
        "fd_prestat_dir_name",
        |mut c: Ctx, fd: i32, at: i32, n: i32| {
            let root = c.data().root.as_os_str().as_bytes().to_vec();
            let name = &root[..root.len().min(n as u32 as usize)];
            code(preopen(fd).and_then(|()| write(&mut c, at, name)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "fd_readdir",
        |mut c: Ctx, fd: i32, buf: i32, size: i32, cookie: i64, out: i32| {
            let entries = listing(&mut c, fd, cookie as u64, size as u32 as usize);
            code(entries.and_then(|bytes| {
                write(&mut c, buf, &bytes).and(write_u32(&mut c, out, bytes.len() as u32))
            }))
        },
    )?;
    Ok(())
}

fn preopen(fd: i32) -> Result<(), i32> {
    if fd == 3 { Ok(()) } else { Err(BADF) }
}
