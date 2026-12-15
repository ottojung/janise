use super::{OsString, absolute, config, positive::positive};
use std::path::PathBuf;

pub struct Arguments {
    pub path: PathBuf,
    pub module: Option<PathBuf>,
    instructions: Option<OsString>,
    memory: Option<OsString>,
}

impl Arguments {
    pub fn parse(args: &[OsString]) -> Result<Self, String> {
        let mut args = args.iter().peekable();
        let mut path = args.next_if(|a| !a.to_string_lossy().starts_with('-'));
        let (mut module, mut instructions, mut memory) = (None, None, None);
        while let Some(flag) = args.next() {
            let slot = match flag.to_str() {
                Some("--path") => &mut path,
                Some("--module") => &mut module,
                Some("--instructions") => &mut instructions,
                Some("--memory") => &mut memory,
                _ => return Err(format!("unexpected argument {flag:?}")),
            };
            if slot.is_some() {
                return Err(format!("duplicate argument {flag:?}"));
            }
            *slot = Some(
                args.next()
                    .ok_or_else(|| format!("{flag:?} needs a value"))?,
            );
        }
        Ok(Self {
            path: absolute(path.ok_or("provide PATH or --path PATH")?)?,
            module: module.map(absolute).transpose()?,
            instructions: instructions.cloned(),
            memory: memory.cloned(),
        })
    }

    pub fn limits(&self, config: &mut config::Config) -> Result<(), String> {
        if let Some(value) = &self.instructions {
            config.valuation_instruction_limit = positive(value, false)?;
        }
        if let Some(value) = &self.memory {
            config.valuation_memory_limit = positive(value, true)?;
        }
        Ok(())
    }
}
