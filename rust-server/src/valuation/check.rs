use super::{Config, Raw, Valuation, parse};

/// A valuation child's result, or why it failed.
pub fn interpret(raw: Raw, config: &Config) -> Result<Valuation, String> {
    match raw {
        Raw::Output(output) => parse(&output),
        Raw::Failed(reason) => Err(reason),
        Raw::Exhausted => Err(format!(
            "it exceeded its limit of {} units of metered WebAssembly work",
            config.valuation_instruction_limit
        )),
    }
}
