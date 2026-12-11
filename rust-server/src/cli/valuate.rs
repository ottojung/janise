use super::limits::{limit_memory, number};
use super::{EXHAUSTED_EXIT, Exit, wasi};
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::process::ExitCode;

/// Child process for one valuation:
/// `janise valuate MODULE PATH ROOT INSTRUCTIONS MEMORY OUTPUT PRESSURE`.
/// MEMORY bounds this whole process's address space and OUTPUT the module's
/// stdout. Exits 0 with the module's stdout, EXHAUSTED_EXIT when the
/// instructions run out, and 1 for any other failure.
pub fn valuate(args: &[OsString]) -> ExitCode {
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(None) => ExitCode::from(EXHAUSTED_EXIT),
        Err(Some(e)) => {
            eprintln!("janise valuate: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[OsString]) -> Result<(), Option<String>> {
    let [module, path, root, instructions, memory, output, pressure] = args else {
        return Err(Some(
            "usage: janise valuate MODULE PATH ROOT INSTRUCTIONS MEMORY OUTPUT PRESSURE".into(),
        ));
    };
    let [instructions, memory, output] = [instructions, memory, output].map(number);
    limit_memory(memory?).map_err(Some)?;
    let module = std::fs::read(module).map_err(|e| Some(format!("cannot read {module:?}: {e}")))?;
    let (exit, stdout) = wasi::run(
        &module,
        [path.as_bytes(), pressure.as_bytes()],
        Path::new(root),
        instructions?,
        output?,
    );
    let _ = std::io::stdout().write_all(&stdout);
    match exit {
        Exit::Code(0) => Ok(()),
        Exit::Exhausted => Err(None),
        Exit::Code(code) => Err(Some(format!("module exited with {code}"))),
        Exit::Error(e) => Err(Some(e)),
    }
}
