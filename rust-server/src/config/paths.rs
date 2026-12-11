use std::env;
use std::path::PathBuf;

/// Locations of Janise's configuration and data, following XDG conventions.
#[derive(Clone, Debug)]
pub struct Paths {
    pub config: PathBuf,
    pub data: PathBuf,
}

impl Paths {
    pub fn from_env() -> Result<Paths, String> {
        let home = || env::var_os("HOME").map(PathBuf::from);
        let config = xdg("XDG_CONFIG_HOME").or_else(|| Some(home()?.join(".config")));
        let data = xdg("XDG_DATA_HOME").or_else(|| Some(home()?.join(".local/share")));
        match (config, data) {
            (Some(config), Some(data)) => Ok(Paths {
                config: config.join("janise"),
                data: data.join("janise"),
            }),
            _ => Err("set HOME or the XDG base directories".into()),
        }
    }
    pub fn config_file(&self) -> PathBuf {
        self.config.join("config.json")
    }
    pub fn registry(&self) -> PathBuf {
        self.data.join("registry.toml")
    }
    pub fn registry_lock(&self) -> PathBuf {
        self.data.join("registry.lock")
    }
    pub fn daemon_lock(&self) -> PathBuf {
        self.data.join("daemon.lock")
    }
    pub fn store(&self) -> PathBuf {
        self.data.join("store")
    }
}

fn xdg(name: &str) -> Option<PathBuf> {
    env::var_os(name)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
}
