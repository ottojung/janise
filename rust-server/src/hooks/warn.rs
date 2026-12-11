use super::{Config, Invocation, run_ok};
use std::path::Path;

pub const WARNING_FILE: &str = "JANISE_WARNING.md";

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
    let file = directory.join(WARNING_FILE);
    let text = format!("# Janise warning\n\n{reason}\n");
    if std::fs::read_to_string(&file).is_ok_and(|old| old == text) {
        return Ok(());
    }
    std::fs::write(&file, text).map_err(|e| format!("cannot write {}: {e}", file.display()))
}
