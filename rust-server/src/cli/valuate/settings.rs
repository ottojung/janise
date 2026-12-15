use super::{Arguments, absolute, config, positive::positive, valuation::Execution};
use std::{path::PathBuf, time::Duration};

impl Arguments {
    pub fn number(&self, key: &str, default: Option<u64>, size: bool) -> Result<u64, String> {
        self.options
            .get(key)
            .map(|v| positive(v, size))
            .transpose()?
            .or(default)
            .ok_or_else(|| format!("{key} is required without configuration"))
    }
    pub fn root(&self, default: Option<&Execution>) -> Result<PathBuf, String> {
        self.options
            .get("--root")
            .map(absolute)
            .transpose()?
            .or_else(|| default.map(|d| d.root.clone()))
            .ok_or("--root is required without configuration".into())
    }

    pub fn execution(&self, config: Option<&config::Config>) -> Result<Execution, String> {
        let defaults = config.map(Execution::from);
        let d = defaults.as_ref();
        let ms = d.map(|d| d.timeout.as_millis().min(u64::MAX as u128) as u64);
        Ok(Execution {
            root: self.root(d)?,
            instructions: self.number("--instructions", d.map(|d| d.instructions), false)?,
            memory: self.number("--memory", d.map(|d| d.memory), true)?,
            output: self.number("--output", d.map(|d| d.output), true)?,
            target_free: self.number("--target-free", d.map(|d| d.target_free), true)?,
            timeout: Duration::from_millis(self.number("--timeout-ms", ms, false)?),
        })
    }

    pub fn configure(&self, config: &mut config::Config) -> Result<(), String> {
        let e = self.execution(Some(config))?;
        config.root = e.root;
        config.valuation_instruction_limit = e.instructions;
        config.valuation_memory_limit = e.memory;
        config.output_limit = e.output;
        config.space_limit_light = e.target_free;
        config.invocation_timeout = e.timeout;
        Ok(())
    }
}
