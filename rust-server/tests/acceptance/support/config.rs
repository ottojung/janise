use super::Env;
use janise::config::Config;
use serde_json::json;
use std::time::Duration;

impl Env {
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
            deleted_path_retention: Duration::from_secs(864_000),
            agent_script: None,
            notification_script: None,
        }
    }

    /// The configuration file that `janise register` runs valuations under.
    pub fn write_config(&self) {
        std::fs::create_dir_all(&self.paths.config).unwrap();
        let config = json!({
            "wake_up_interval": "5 minutes",
            "space_limit_warning": "3KB",
            "space_limit_light": "2KB",
            "space_limit_emergency": "1KB",
            "root": self.root,
            "bin": self.root.join(".bin"),
            "valuation_instruction_limit": 1_000_000,
            "valuation_memory_limit": "64MB",
            "output_limit": "1MB",
            "invocation_timeout": "5 seconds",
            "deleted_path_retention": "10 days",
            "agent_script": null,
            "notification_script": null,
        });
        std::fs::write(self.paths.config_file(), config.to_string()).unwrap();
    }
}
