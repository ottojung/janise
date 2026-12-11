mod args;

use super::errno::{self, code};
use super::mem::{self, Ctx, write, write_u32, write_u64};
use super::{MODULE, State};
use args::{args_get, clock, random};
use wasmi::{Error, Linker};

/// Arguments, an empty environment, clocks, randomness and exit.
pub fn link(linker: &mut Linker<State>) -> Result<(), Error> {
    linker.func_wrap(
        MODULE,
        "args_sizes_get",
        |mut c: Ctx, count: i32, size: i32| {
            let args = c.data().args.clone();
            let total = args.iter().map(|a| a.len() as u32 + 1).sum();
            code(write_u32(&mut c, count, args.len() as u32).and(write_u32(&mut c, size, total)))
        },
    )?;
    linker.func_wrap(MODULE, "args_get", |mut c: Ctx, argv: i32, buf: i32| {
        code(args_get(&mut c, argv, buf))
    })?;
    linker.func_wrap(
        MODULE,
        "environ_sizes_get",
        |mut c: Ctx, count: i32, size: i32| {
            code(write_u32(&mut c, count, 0).and(write_u32(&mut c, size, 0)))
        },
    )?;
    linker.func_wrap(MODULE, "environ_get", |_: Ctx, _: i32, _: i32| 0)?;
    linker.func_wrap(MODULE, "clock_res_get", |mut c: Ctx, _: i32, out: i32| {
        code(write_u64(&mut c, out, 1))
    })?;
    linker.func_wrap(
        MODULE,
        "clock_time_get",
        |mut c: Ctx, id: i32, _: i64, out: i32| {
            code(clock(&c, id).and_then(|time| write_u64(&mut c, out, time)))
        },
    )?;
    linker.func_wrap(MODULE, "random_get", |mut c: Ctx, buf: i32, length: i32| {
        code(write(&mut c, buf, &random(length)))
    })?;
    linker.func_wrap(
        MODULE,
        "proc_exit",
        |_: Ctx, status: i32| -> Result<(), Error> { Err(Error::i32_exit(status)) },
    )?;
    linker.func_wrap(MODULE, "sched_yield", |_: Ctx| 0)?;
    Ok(())
}
