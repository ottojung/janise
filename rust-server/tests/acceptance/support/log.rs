use super::Env;
use janise::config::Config;
use std::path::PathBuf;

impl Env {
    pub fn at(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }

    /// A global notification script that logs each deleted path.
    pub fn logging(&self, config: &mut Config) {
        let log = self.temp.path().join("deleted.log");
        let script = self.script("log", &format!("echo \"$3\" >> '{}'", log.display()));
        config.notification_script = Some(script);
    }

    /// Paths reported deleted, relative to the root, in order.
    pub fn deleted(&self) -> Vec<String> {
        let log = std::fs::read_to_string(self.temp.path().join("deleted.log"));
        let prefix = format!("{}/", self.root.display());
        let lines = log.unwrap_or_default();
        lines
            .lines()
            .map(|l| l.trim_start_matches(&prefix).to_string())
            .collect()
    }
}
