use super::{Config, Path, PathBuf, Raw, available, wasi};
use std::{os::unix::ffi::OsStrExt, time::Duration};

pub struct Execution {
    pub root: PathBuf,
    pub instructions: u64,
    pub memory: u64,
    pub output: u64,
    pub target_free: u64,
    pub timeout: Duration,
}

impl From<&Config> for Execution {
    fn from(c: &Config) -> Self {
        Self {
            root: c.root.clone(),
            instructions: c.valuation_instruction_limit,
            memory: c.valuation_memory_limit,
            output: c.output_limit,
            target_free: c.space_limit_light,
            timeout: c.invocation_timeout,
        }
    }
}

impl Execution {
    pub fn run(&self, module: &Path, path: &Path) -> Raw {
        let bytes = match std::fs::read(module) {
            Ok(bytes) => bytes,
            Err(e) => return Raw::Failed(format!("cannot read {module:?}: {e}")),
        };
        let free = path.ancestors().find_map(|p| available(p).ok());
        let pressure =
            serde_json::json!({"available_bytes":free,"target_free_bytes":self.target_free})
                .to_string();
        let (exit, stdout) = wasi::run(
            &bytes,
            [path.as_os_str().as_bytes(), pressure.as_bytes()],
            &self.root,
            self.instructions,
            self.output,
        );
        match exit {
            wasi::Exit::Code(0) => Raw::Output(stdout),
            wasi::Exit::Exhausted => Raw::Exhausted,
            wasi::Exit::Code(code) => Raw::Failed(format!("module exited with {code}")),
            wasi::Exit::Error(e) => Raw::Failed(e),
        }
    }
}
