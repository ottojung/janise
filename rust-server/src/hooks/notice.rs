use super::{Config, Invocation, run_ok};
use std::ffi::OsString;
use std::path::Path;

use super::notice_file::write_notice;

/// Tell the owner of a deleted item, at its original path.
pub fn notify(
    path: &Path,
    directory: bool,
    script: Option<&Path>,
    reason: &str,
    config: &Config,
    retained: bool,
) {
    let result = match script {
        Some(script) => call(script, vec![path.into(), reason.into()], config),
        None if directory => write_notice(path, reason, retained),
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
