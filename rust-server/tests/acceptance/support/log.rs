use super::Env;
use janise::config::Config;
use janise::hooks::WARNING_PREFIX;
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

    /// The default warnings in a directory, sorted, checking their random names.
    pub fn warnings(&self, directory: &str) -> Vec<String> {
        let entries = std::fs::read_dir(self.at(directory)).unwrap().flatten();
        let names = entries.map(|e| e.file_name().into_string().unwrap());
        let ours = names.filter_map(|n| n.strip_prefix(WARNING_PREFIX).map(str::to_owned));
        let read = |name: String| {
            let digits = name.strip_suffix(".md").unwrap();
            assert!(digits.len() == 16 && digits.bytes().all(|b| b.is_ascii_hexdigit()));
            let file = self.at(directory).join(format!("{WARNING_PREFIX}{name}"));
            std::fs::read_to_string(file).unwrap()
        };
        let mut warnings: Vec<String> = ours.map(read).collect();
        warnings.sort();
        warnings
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
