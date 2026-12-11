use super::support::{Env, JANISE, wasm};
use serde_json::json;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[test]
fn the_daemon_collects_from_its_configuration_and_runs_alone() {
    let env = Env::new();
    env.file("junk/data", 10);
    env.file("keep/data", 10);
    env.register("keep", &wasm::infinite(), &[]);
    std::fs::create_dir_all(&env.paths.config).unwrap();
    let config = json!({
        "wake_up_interval": "3600 seconds",
        "space_limit_warning": "1000TB",
        "space_limit_light": "999TB",
        "space_limit_emergency": "1B",
        "root": env.root,
        "bin": env.root.join(".bin"),
        "valuation_instruction_limit": 1_000_000,
        "valuation_memory_limit": "256MB",
        "output_limit": "1MB",
        "invocation_timeout": "30 seconds",
        "deleted_path_retention": "10 days",
        "agent_script": null,
        "notification_script": null,
    });
    std::fs::write(env.paths.config_file(), config.to_string()).unwrap();
    let home = env.temp.path();
    let mut daemon = Command::new(JANISE)
        .arg("run")
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while env.at("junk/data").exists() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    let second = env.janise(&["run"]);
    daemon.kill().unwrap();
    daemon.wait().unwrap();
    assert!(!env.at("junk/data").exists() && env.at("keep/data").exists());
    assert!(!second.status.success());
    let error = String::from_utf8(second.stderr).unwrap();
    assert!(error.contains("another janise daemon is running"));
}
