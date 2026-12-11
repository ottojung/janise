use super::{HOOK_TIMEOUT, Invocation, run_ok};
use std::ffi::OsString;
use std::path::Path;

pub const NOTICE_FILE: &str = "JANISE_NOTISE.md";

/// Tell the owner of a deleted item, at its original path.
pub fn notify(path: &Path, directory: bool, script: Option<&Path>, reason: &str, cwd: &Path) {
    let result = match script {
        Some(script) => call(script, vec![path.into(), reason.into()], cwd),
        None if directory => write_notice(path, reason),
        None => Ok(()),
    };
    if let Err(e) = result {
        eprintln!("janise: notice for {} failed: {e}", path.display());
    }
}

/// Run the operator's global notification script.
pub fn global(script: &Path, urgency: &str, path: &Path, reason: &str, cwd: &Path) {
    let args = vec![
        "--urgency".into(),
        urgency.into(),
        path.into(),
        reason.into(),
    ];
    if let Err(e) = call(script, args, cwd) {
        eprintln!("janise: global notification failed: {e}");
    }
}

fn call(program: &Path, args: Vec<OsString>, cwd: &Path) -> Result<(), String> {
    let call = Invocation {
        program,
        args,
        stdin: None,
        cwd,
        capture: false,
        timeout: HOOK_TIMEOUT,
    };
    run_ok(call).map(|_| ())
}

fn write_notice(path: &Path, reason: &str) -> Result<(), String> {
    let text = format!("# Deleted by Janise\n\n{reason}\n");
    std::fs::create_dir(path)
        .and_then(|()| std::fs::write(path.join(NOTICE_FILE), text))
        .map_err(|e| format!("cannot write notice in {}: {e}", path.display()))
}
