mod rw;

use super::errno::{self, code};
use super::mem::{self, Ctx, write_u32, write_u64};
use super::{Handle, MODULE, State};
use rw::{fd_read, fd_write, seek};
use std::io::SeekFrom;
use wasmi::{Error, Linker};

/// Reading opened files and writing stdout and stderr only.
pub fn link(linker: &mut Linker<State>) -> Result<(), Error> {
    linker.func_wrap(
        MODULE,
        "fd_write",
        |mut c: Ctx, fd: i32, v: i32, n: i32, out: i32| -> Result<i32, Error> {
            let written = fd_write(&mut c, fd, v, n);
            let limit = c.data().output;
            if c.data().stdout.len() as u64 > limit {
                return Err(Error::new(format!("output exceeds {limit} bytes")));
            }
            Ok(code(
                written.and_then(|count| write_u32(&mut c, out, count)),
            ))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "fd_read",
        |mut c: Ctx, fd: i32, v: i32, n: i32, out: i32| {
            code(fd_read(&mut c, fd, v, n).and_then(|count| write_u32(&mut c, out, count)))
        },
    )?;
    linker.func_wrap(
        MODULE,
        "fd_seek",
        |mut c: Ctx, fd: i32, by: i64, w: i32, out: i32| {
            let from = match w {
                0 => SeekFrom::Start(by as u64),
                1 => SeekFrom::Current(by),
                _ => SeekFrom::End(by),
            };
            code(seek(&mut c, fd, from).and_then(|at| write_u64(&mut c, out, at)))
        },
    )?;
    linker.func_wrap(MODULE, "fd_tell", |mut c: Ctx, fd: i32, out: i32| {
        code(seek(&mut c, fd, SeekFrom::Current(0)).and_then(|at| write_u64(&mut c, out, at)))
    })?;
    linker.func_wrap(MODULE, "fd_close", |mut c: Ctx, fd: i32| {
        let open = c.data_mut().handle(fd).map(|_| ());
        code(open.map(|()| c.data_mut().fds[fd as usize] = None))
    })?;
    Ok(())
}
