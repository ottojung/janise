use super::{Config, Invocation, run_ok};
use std::ffi::OsString;
use std::path::Path;

pub const NOTICE_FILE: &str = "JANISE_NOTISE.md";

/// Tell the owner of a deleted item, at its original path.
pub fn notify(path: &Path, directory: bool, script: Option<&Path>, reason: &str, config: &Config) {
    let result = match script {
        Some(script) => call(script, vec![path.into(), reason.into()], config),
        None if directory => write_notice(path, reason),
        None => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("janise: notice for {} failed: {e}", path.display());
    }
}

/// Run the operator's global notification script.
pub fn global(script: &Path, urgency: &str, path: &Path, reason: &str, config: &Config) {
    let args = vec![
        "--urgency".into(),
        urgency.into(),
        path.into(),
        reason.into(),
    ];
    if let Err(e) = call(script, args, config) {
        eprintln!("janise: global notification failed: {e}");
    }
}

fn call(program: &Path, args: Vec<OsString>, config: &Config) -> Result<(), String> {
    let call = Invocation {
        program,
        args,
        stdin: None,
        cwd: &config.root,
        capture: None,
        timeout: config.invocation_timeout,
    };
    run_ok(call).map(|_| ())
}

/// Whether `path` is a directory holding only its deletion notice.
pub fn only_notice(path: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(path) else {
        return false;
    };
    let names: Vec<_> = entries.take(2).flatten().map(|e| e.file_name()).collect();
    names.len() == 1 && names[0] == NOTICE_FILE
}

fn write_notice(path: &Path, reason: &str) -> Result<(), String> {
    let text = format!("# Deleted by Janise\n\n{reason}\n");
    std::fs::create_dir(path)
        .and_then(|()| std::fs::write(path.join(NOTICE_FILE), text))
        .map_err(|e| format!("cannot write notice in {}: {e}", path.display()))
}
