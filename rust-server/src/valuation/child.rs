use super::{Config, Invocation, available, run_process};
use std::path::Path;

/// Exit status of `janise _valuate` when the instruction limit is exhausted.
pub const EXHAUSTED_EXIT: u8 = 86;

/// What a valuation's child process produced.
pub enum Raw {
    Output(Vec<u8>),
    Exhausted,
    Failed(String),
}

/// Run a stored module in a child `janise _valuate` process under the
/// configured limits. Only exhausting instructions is `Exhausted`; the
/// memory and output limits and the wall-clock backstop are ordinary failures.
pub fn run(janise: &Path, module: &Path, path: &Path, config: &Config) -> Raw {
    let limits = [
        config.valuation_instruction_limit,
        config.valuation_memory_limit,
        config.output_limit,
    ];
    let mut args = vec!["_valuate".into(), module.into(), path.into()];
    args.push(config.root.clone().into());
    args.extend(limits.map(|limit| limit.to_string().into()));
    let free = path.ancestors().find_map(|parent| available(parent).ok());
    args.push(
        serde_json::json!({
            "available_bytes": free, "target_free_bytes": config.space_limit_light,
        })
        .to_string()
        .into(),
    );
    let call = Invocation {
        program: janise,
        args,
        stdin: None,
        cwd: &config.root,
        capture: Some(config.output_limit),
        timeout: config.invocation_timeout,
    };
    match run_process(call) {
        Err(e) => Raw::Failed(e),
        Ok((status, output)) if status.success() => Raw::Output(output),
        Ok((status, _)) if status.code() == Some(EXHAUSTED_EXIT.into()) => Raw::Exhausted,
        Ok((status, _)) => Raw::Failed(format!("valuation failed with {status}")),
    }
}
