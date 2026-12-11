use super::{Config, Invocation, date, run_ok};
use std::io::{ErrorKind, Write};
use std::path::Path;

/// Default warnings are `JANISE_WARNING-<16 hex digits>.md`, named by a
/// hash of the reason: distinct warnings accumulate, repeated ones do not.
pub const WARNING_PREFIX: &str = "JANISE_WARNING-";

/// Warn the owner of `directory`, through the custom script if registered.
pub fn warn(directory: &Path, script: Option<&Path>, reason: &str, config: &Config) {
    let result = match script {
        Some(script) => run_ok(Invocation {
            program: script,
            args: vec![directory.into(), reason.into()],
            stdin: None,
            cwd: &config.root,
            capture: None,
            timeout: config.invocation_timeout,
        })
        .map(|_| ()),
        None => write_warning(directory, reason),
    };
    match result {
        Ok(()) => println!("janise: warned {}: {reason}", directory.display()),
        Err(e) => eprintln!("janise: warning {} failed: {e}", directory.display()),
    }
}

fn write_warning(directory: &Path, reason: &str) -> Result<(), String> {
    let file = directory.join(format!("{WARNING_PREFIX}{:016x}.md", fnv(reason)));
    let text = format!("# Janise warning\n\nDate: {}\n\n{reason}\n", date::now());
    let created = std::fs::File::create_new(&file).and_then(|mut f| f.write_all(text.as_bytes()));
    match created {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
        created => created.map_err(|e| format!("cannot write {}: {e}", file.display())),
    }
}

/// 64-bit FNV-1a, stable across builds so duplicates stay recognizable.
fn fnv(text: &str) -> u64 {
    let step = |hash: u64, byte: &u8| (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3);
    text.as_bytes().iter().fold(0xcbf2_9ce4_8422_2325, step)
}
