use std::path::PathBuf;

/// One registered path and the store directory holding its private copies.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub path: PathBuf,
    pub store: PathBuf,
    pub notification_script: bool,
    pub warning_script: bool,
    pub metadata: Option<String>,
}

impl Item {
    pub fn valuation_module(&self) -> PathBuf {
        self.store.join("valuation.wasm")
    }
    pub fn notify_script(&self) -> Option<PathBuf> {
        self.notification_script.then(|| self.store.join("notify"))
    }
    pub fn warn_script(&self) -> Option<PathBuf> {
        self.warning_script.then(|| self.store.join("warn"))
    }
}
