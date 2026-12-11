use super::{JANISE, Temp};
use janise::config::{Config, Paths};
use std::path::PathBuf;
use std::process::{Command, Output};
use std::time::Duration;

/// An isolated Janise installation: a root to collect and private XDG homes.
pub struct Env {
    pub temp: Temp,
    pub root: PathBuf,
    pub paths: Paths,
}

impl Env {
    pub fn new() -> Env {
        let temp = Temp::new();
        let root = temp.path().join("root");
        std::fs::create_dir(&root).unwrap();
        let paths = Paths {
            config: temp.path().join("config/janise"),
            data: temp.path().join("data/janise"),
        };
        let env = Env { temp, root, paths };
        assert!(env.janise(&["init"]).status.success());
        env
    }

    /// Run the janise binary with this installation's XDG directories.
    pub fn janise(&self, args: &[&str]) -> Output {
        let home = self.temp.path();
        let output = Command::new(JANISE)
            .args(args)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .current_dir(home)
            .output();
        output.unwrap()
    }

    /// Limits in bytes; the bin lives inside the root.
    pub fn config(&self, warning: u64, light: u64, emergency: u64) -> Config {
        Config {
            wake_up_interval: Duration::from_secs(1),
            space_limit_warning: warning,
            space_limit_light: light,
            space_limit_emergency: emergency,
            root: self.root.clone(),
            bin: self.root.join(".bin"),
            valuation_instruction_limit: 1_000_000,
            valuation_memory_limit: 256_000_000,
            output_limit: 1_000_000,
            invocation_timeout: Duration::from_secs(5),
            agent_script: None,
            notification_script: None,
        }
    }
}
