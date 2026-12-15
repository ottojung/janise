use super::{Path, limit_memory, timeout, valuation};
use std::io::Write;

pub fn run(execution: &valuation::Execution, module: &Path, path: &Path) -> Result<(), String> {
    timeout::set(execution.timeout)?;
    limit_memory(execution.memory)?;
    let raw = execution.run(module, path);
    timeout::set(std::time::Duration::ZERO)?;
    match raw {
        valuation::Raw::Output(bytes) => std::io::stdout()
            .write_all(&bytes)
            .map_err(|e| e.to_string()),
        valuation::Raw::Exhausted => std::process::exit(valuation::EXHAUSTED_EXIT.into()),
        valuation::Raw::Failed(e) => Err(e),
    }
}
