use super::errno::{code, from_io};
use super::filestat::{fd_stat, filestat};
use super::mem::{Ctx, read, write};
use super::resolve::resolve;
use super::{MODULE, State};
use wasmi::{Error, Linker};

/// File status of descriptors and paths.
pub fn link(linker: &mut Linker<State>) -> Result<(), Error> {
    linker.func_wrap(
        MODULE,
        "fd_filestat_get",
        |mut c: Ctx, fd: i32, out: i32| {
            code(fd_stat(&mut c, fd).and_then(|stat| write(&mut c, out, &stat)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "path_filestat_get",
        |mut c: Ctx, fd: i32, flags: i32, at: i32, length: i32, out: i32| {
            let path = read(&c, at, length).and_then(|p| resolve(c.data_mut(), fd, &p));
            let stat = path.and_then(|path| match flags & 1 {
                0 => std::fs::symlink_metadata(path).map_err(from_io),
                _ => std::fs::metadata(path).map_err(from_io),
            });
            code(stat.and_then(|meta| write(&mut c, out, &filestat(&meta))))
        },
    )?;
    linker.func_wrap(MODULE, "fd_fdstat_get", |mut c: Ctx, fd: i32, out: i32| {
        let kind = fd_stat(&mut c, fd).map(|stat| stat[16]);
        let fdstat = kind.map(|k| [[k, 0, 0, 0, 0, 0, 0, 0], [255; 8], [255; 8]].concat());
        code(fdstat.and_then(|fdstat| write(&mut c, out, &fdstat)))
    })?;
    Ok(())
}
