use super::{Config, Raw, Valuation, parse, run};
use std::path::Path;

/// A valuation child's result, or why it failed.
pub fn interpret(raw: Raw, config: &Config) -> Result<Valuation, String> {
    interpret_with_limit(raw, config.valuation_instruction_limit)
}

pub fn interpret_with_limit(raw: Raw, instructions: u64) -> Result<Valuation, String> {
    match raw {
        Raw::Output(output) => parse(&output),
        Raw::Failed(reason) => Err(reason),
        Raw::Exhausted => Err(format!(
            "it exceeded its limit of {} units of metered WebAssembly work",
            instructions
        )),
    }
}

/// Run a module once on a path with this executable, as registration does.
pub fn check(module: &Path, path: &Path, config: &Config) -> Result<Valuation, String> {
    let janise = std::env::current_exe().map_err(|e| format!("cannot locate janise: {e}"))?;
    interpret(run(&janise, module, path, config), config)
}
