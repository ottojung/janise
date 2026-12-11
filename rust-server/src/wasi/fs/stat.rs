use super::beneath::stat;
use super::errno::code;
use super::filestat::{fd_stat, filestat};
use super::mem::{Ctx, read, write};
use super::{Handle, MODULE, State};
use wasmi::{Error, Linker};

const READ: u64 = 1 << 1 | 1 << 2 | 1 << 5;
const WRITE: u64 = 1 << 6;
const LOOKUP: u64 = 1 << 13 | 1 << 14 | 1 << 15 | 1 << 18;
const FILESTAT: u64 = 1 << 21;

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
            let meta =
                read(&c, at, length).and_then(|p| stat(c.data_mut(), fd, &p, flags & 1 != 0));
            code(meta.and_then(|meta| write(&mut c, out, &filestat(&meta))))
        },
    )?;
    linker.func_wrap(MODULE, "fd_fdstat_get", |mut c: Ctx, fd: i32, out: i32| {
        let kind = fd_stat(&mut c, fd).map(|stat| stat[16]);
        let fdstat = kind.and_then(|kind| {
            let (base, inheriting) = rights(c.data_mut().handle(fd)?);
            let head = [kind, 0, 0, 0, 0, 0, 0, 0];
            Ok([head, base.to_le_bytes(), inheriting.to_le_bytes()].concat())
        });
        code(fdstat.and_then(|fdstat| write(&mut c, out, &fdstat)))
    })?;
    Ok(())
}

/// The rights this host supports on a descriptor and on what it opens.
fn rights(handle: &Handle) -> (u64, u64) {
    match handle {
        Handle::Stdout | Handle::Stderr => (WRITE | FILESTAT, 0),
        Handle::File(_) => (READ | FILESTAT, 0),
        Handle::Dir(_) => (LOOKUP | FILESTAT, LOOKUP | READ | FILESTAT),
    }
}
