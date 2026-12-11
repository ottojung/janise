use super::{EXHAUSTED_EXIT, Exit, wasi};
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::ExitCode;

/// Child process for one valuation: `janise valuate MODULE PATH ROOT LIMIT`.
/// Exits 0 with the module's stdout, EXHAUSTED_EXIT when the instruction
/// limit runs out, and 1 for any other failure.
pub fn valuate(args: &[OsString]) -> ExitCode {
    let [module, path, root, limit] = args else {
        eprintln!("usage: janise valuate MODULE PATH ROOT LIMIT");
        return ExitCode::FAILURE;
    };
    let Some(limit) = limit.to_str().and_then(|l| l.parse().ok()) else {
        eprintln!("janise valuate: invalid instruction limit {limit:?}");
        return ExitCode::FAILURE;
    };
    let module = match std::fs::read(module) {
        Ok(module) => module,
        Err(e) => {
            eprintln!("janise valuate: cannot read {module:?}: {e}");
            return ExitCode::FAILURE;
        }
    };
    let (exit, stdout) = wasi::run(&module, path.as_bytes(), Path::new(root), limit);
    let _ = std::io::stdout().write_all(&stdout);
    match exit {
        Exit::Code(0) => ExitCode::SUCCESS,
        Exit::Exhausted => ExitCode::from(EXHAUSTED_EXIT),
        Exit::Code(code) => {
            eprintln!("janise valuate: module exited with {code}");
            ExitCode::FAILURE
        }
        Exit::Error(e) => {
            eprintln!("janise valuate: {e}");
            ExitCode::FAILURE
        }
    }
}
