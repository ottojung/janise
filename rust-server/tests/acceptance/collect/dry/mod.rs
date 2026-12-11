use super::{Env, Fake, wasm};
use serde_json::json;
use std::path::{Path, PathBuf};

mod emergency;
mod light;

/// The root, registry and stores: everything a dry run must leave alone.
fn state(env: &Env) -> Vec<(PathBuf, Vec<u8>)> {
    [snapshot(&env.root), snapshot(&env.paths.data)].concat()
}

/// Every entry under `path`, with each file's contents.
fn snapshot(path: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let meta = std::fs::symlink_metadata(path).unwrap();
    let mut entries = vec![];
    if meta.is_dir() {
        entries.push((path.to_path_buf(), b"directory".to_vec()));
        let mut children: Vec<PathBuf> = std::fs::read_dir(path)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        children.sort();
        children.iter().for_each(|c| entries.extend(snapshot(c)));
    } else {
        entries.push((path.to_path_buf(), std::fs::read(path).unwrap()));
    }
    entries
}

/// `janise run --dry` under the given limits; its stdout.
fn dry(env: &Env, warning: &str, light: &str, emergency: &str) -> String {
    let config = json!({
        "wake_up_interval": "5 minutes",
        "space_limit_warning": warning,
        "space_limit_light": light,
        "space_limit_emergency": emergency,
        "root": env.root,
        "bin": env.root.join(".bin"),
        "valuation_instruction_limit": 1_000_000,
        "valuation_memory_limit": "64MB",
        "output_limit": "1MB",
        "invocation_timeout": "5 seconds",
        "deleted_path_retention": "10 days",
        "agent_script": null,
        "notification_script": null,
    });
    std::fs::write(env.paths.config_file(), config.to_string()).unwrap();
    let output = env.janise(&["run", "--dry"]);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}
