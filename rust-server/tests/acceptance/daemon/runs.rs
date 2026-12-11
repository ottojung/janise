use super::{Env, JANISE, wasm};
use serde_json::{Value, json};
use std::fs::{self, File};
use std::process::{Child, Command};
use std::time::{Duration, Instant};

pub struct Run(pub Child);

impl Run {
    pub fn start(env: &Env, args: &[&str]) -> Self {
        let home = env.temp.path();
        let child = Command::new(JANISE)
            .args(args)
            .env("XDG_CONFIG_HOME", home.join("config"))
            .env("XDG_DATA_HOME", home.join("data"))
            .stdout(File::create(home.join("output")).unwrap())
            .spawn()
            .unwrap();
        Self(child)
    }
}

impl Drop for Run {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

pub fn fixture(interval: &str) -> Env {
    let env = Env::new();
    env.file("junk/data", 10);
    env.file("keep/data", 10);
    env.register("keep", &wasm::infinite(), &[]);
    let path = env.paths.config_file();
    let mut config: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    config["wake_up_interval"] = json!(interval);
    config["space_limit_warning"] = json!("1000TB");
    config["space_limit_light"] = json!("999TB");
    fs::write(path, config.to_string()).unwrap();
    env
}

pub fn wait_until(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(4);
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    false
}
