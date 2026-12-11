//! A read-only WASI preview 1 host for valuations, metered by fuel.

mod deny;
mod engine;
mod errno;
mod fs;
mod io;
mod mem;
mod proc;
mod state;

use state::{Handle, State};
use std::fs::File;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use wasmi::{Config, Engine, Store, TrapCode};

const MODULE: &str = "wasi_snapshot_preview1";

#[derive(Debug, PartialEq)]
pub enum Exit {
    Code(i32),
    Exhausted,
    Error(String),
}

/// Run `module` with `arg` as its sole argument and `root` preopened
/// read-only, with `fuel` units of metered work. Printing more than
/// `output` bytes on stdout is an error. Returns its stdout.
pub fn run(module: &[u8], arg: &[u8], root: &Path, fuel: u64, output: u64) -> (Exit, Vec<u8>) {
    let mut options = File::options();
    let dir = match options
        .read(true)
        .custom_flags(libc::O_DIRECTORY)
        .open(root)
    {
        Ok(dir) => dir,
        Err(e) => {
            return (
                Exit::Error(format!("cannot open root {root:?}: {e}")),
                vec![],
            );
        }
    };
    let mut config = Config::default();
    config.consume_fuel(true);
    let engine = Engine::new(&config);
    let args = vec![b"valuation".to_vec(), arg.to_vec()];
    let mut store = Store::new(&engine, State::new(args, root.to_path_buf(), dir, output));
    let exit = match engine::execute(&engine, &mut store, module, fuel) {
        Ok(()) => Exit::Code(0),
        Err(error) => match (error.i32_exit_status(), error.as_trap_code()) {
            (Some(status), _) => Exit::Code(status),
            (None, Some(TrapCode::OutOfFuel)) => Exit::Exhausted,
            _ => Exit::Error(error.to_string()),
        },
    };
    (exit, std::mem::take(&mut store.data_mut().stdout))
}
