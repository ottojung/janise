use super::{Env, fs, payload, wasm};
use janise::hooks::NOTICE_FILE;
use serde_json::Value;

#[test]
fn a_staging_notice_explains_recovery_and_the_cost_of_inflated_valuations() {
    let env = Env::new();
    env.file("cache/data", 10);
    env.file("other/keep", 10);
    env.register("cache", &wasm::value("NONE", "0"), &[]);
    let config = env.paths.config_file();
    let mut cfg: Value = serde_json::from_slice(&fs::read(&config).unwrap()).unwrap();
    cfg["space_limit_light"] = "999TB".into();
    cfg["space_limit_emergency"] = "1B".into();
    fs::write(&config, cfg.to_string()).unwrap();
    let run = env.janise(&["run", "--one", "--without-agent"]);
    assert!(run.status.success(), "{run:?}");
    let output = String::from_utf8(run.stdout).unwrap();
    assert!(output.contains("after moving to bin") && output.contains("effective bytes"));
    let stored = payload(&env, "cache");
    let notice = fs::read_to_string(env.at("cache").join(NOTICE_FILE)).unwrap();
    for text in [
        "Moved to bin",
        "To restore",
        "artificially raising",
        "emergency pressure",
    ] {
        assert!(notice.contains(text), "{notice}");
    }
    assert!(notice.contains(stored.to_str().unwrap()));
    assert!(stored.join("data").exists() && !env.at("cache/data").exists());
    assert_eq!(fs::read_dir(env.at("other")).unwrap().count(), 1);
    assert!(env.at("other/keep").exists());
}
