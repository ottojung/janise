use super::{Invocation, run_process};
use std::path::Path;
use std::time::Duration;

/// Exit status of `janise valuate` when the instruction limit is exhausted.
pub const EXHAUSTED_EXIT: u8 = 86;

/// What a valuation's child process produced.
pub enum Raw {
    Output(Vec<u8>),
    Exhausted,
    Failed(String),
}

/// Run a stored module in a child `janise valuate` process. The wall-clock
/// backstop kills the child; it is an ordinary failure.
pub fn run(
    janise: &Path,
    module: &Path,
    path: &Path,
    root: &Path,
    limit: u64,
    backstop: Duration,
) -> Raw {
    let args = vec![
        "valuate".into(),
        module.into(),
        path.into(),
        root.into(),
        limit.to_string().into(),
    ];
    let call = Invocation {
        program: janise,
        args,
        stdin: None,
        cwd: root,
        capture: true,
        timeout: backstop,
    };
    match run_process(call) {
        Err(e) => Raw::Failed(e),
        Ok((status, output)) if status.success() => Raw::Output(output),
        Ok((status, _)) if status.code() == Some(EXHAUSTED_EXIT.into()) => Raw::Exhausted,
        Ok((status, _)) => Raw::Failed(format!("valuation failed with {status}")),
    }
}
