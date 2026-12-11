use super::{Config, Invocation, random, run_ok};
use std::path::Path;

/// Default warnings are `JANISE_WARNING-<16 hex digits>.md`, a fresh
/// random name each time, so that warnings rarely replace one another.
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
    let file = directory.join(format!("{WARNING_PREFIX}{:016x}.md", random()));
    let text = format!("# Janise warning\n\n{reason}\n");
    std::fs::write(&file, text).map_err(|e| format!("cannot write {}: {e}", file.display()))
}
