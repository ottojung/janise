mod arguments;
use super::{Config, Execution, Invocation, run_process};
use std::path::Path;

/// Exit status of `janise valuate --module MODULE --raw` when the instruction limit is exhausted.
pub const EXHAUSTED_EXIT: u8 = 86;

/// What a valuation's child process produced.
pub enum Raw {
    Output(Vec<u8>),
    Exhausted,
    Failed(String),
}

/// Run a stored module in a child `janise valuate --module MODULE --raw` process under the
/// configured limits. Only exhausting instructions is `Exhausted`; the
/// memory and output limits and the wall-clock backstop are ordinary failures.
pub fn run(janise: &Path, module: &Path, path: &Path, config: &Config) -> Raw {
    run_with_settings(janise, module, path, &Execution::from(config))
}

pub fn run_with_settings(janise: &Path, module: &Path, path: &Path, config: &Execution) -> Raw {
    let args = arguments::args(module, path, config);
    let call = Invocation {
        program: janise,
        args,
        stdin: None,
        cwd: &config.root,
        capture: Some(config.output),
        timeout: config.timeout,
    };
    match run_process(call) {
        Err(e) => Raw::Failed(e),
        Ok((status, output)) if status.success() => Raw::Output(output),
        Ok((status, _)) if status.code() == Some(EXHAUSTED_EXIT.into()) => Raw::Exhausted,
        Ok((status, _)) => Raw::Failed(format!("valuation failed with {status}")),
    }
}
