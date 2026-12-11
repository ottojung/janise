use super::{JANISE, Temp};
use janise::config::Paths;
use std::path::PathBuf;
use std::process::{Command, Output};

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
        env.write_config();
        env
    }

    /// Run the janise binary with this installation's XDG directories.
    pub fn janise(&self, args: &[&str]) -> Output {
        let home = self.temp.path();
        Command::new(JANISE)
            .args(args)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .current_dir(home)
            .output()
            .unwrap()
    }
}
