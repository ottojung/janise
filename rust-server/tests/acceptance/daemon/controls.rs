use super::{Env, fixture};
use serde_json::{Value, json};
use std::fs;

fn agent_fixture() -> Env {
    let env = fixture("3600 seconds");
    env.file("junk/data", 10000);
    env.file("z-choice", 10);
    let answer = json!({"delete": [env.at("z-choice")], "reason": "easy to rebuild"});
    let agent = env.script("choose", &format!("printf '%s' '{answer}'"));
    let path = env.paths.config_file();
    let mut cfg: Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    cfg["agent_script"] = json!(agent);
    cfg["space_limit_emergency"] = json!("998TB");
    fs::write(path, cfg.to_string()).unwrap();
    env
}

#[test]
fn dry_agent_overrides_combine_with_critical_and_one() {
    let env = agent_fixture();
    for (agent, selected) in [
        ("--without-agent", "/junk "),
        ("--with-agent", "/z-choice "),
    ] {
        let run = env.janise(&["run", "--dry", "--one", "--mode", "critical", agent]);
        assert!(run.status.success());
        let output = String::from_utf8_lossy(&run.stdout);
        let actions: Vec<_> = output
            .lines()
            .filter(|s| s.contains("would delete"))
            .collect();
        assert_eq!(actions.len(), 1, "{output}");
        assert!(actions[0].contains(selected), "{output}");
        assert_eq!(output.contains("easy to rebuild"), agent == "--with-agent");
    }
    assert!(env.at("junk/data").exists() && env.at("z-choice").exists());
}

#[test]
fn live_one_stops_after_the_first_target_even_when_it_is_a_directory() {
    let env = agent_fixture();
    let run = env.janise(&["run", "--one", "--mode", "critical", "--without-agent"]);
    assert!(run.status.success() && !env.at("junk/data").exists() && env.at("z-choice").exists());
    assert!(String::from_utf8_lossy(&run.stdout).contains("after deletion"));
}

#[test]
fn contradictory_agent_options_are_rejected() {
    let env = agent_fixture();
    let run = env.janise(&["run", "--dry", "--with-agent", "--without-agent"]);
    assert!(!run.status.success());
}
