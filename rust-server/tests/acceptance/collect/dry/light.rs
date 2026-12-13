use super::{Env, dry, run, state};

#[test]
fn a_light_dry_run_consults_the_agent_and_leaves_candidates_unchanged() {
    let env = Env::new();
    env.file("a", 100);
    let marker = env.temp.path().join("agent-called");
    let agent = env.script(
        "agent",
        &format!("touch '{}'; echo '{{\"abstain\": true}}'", marker.display()),
    );
    let before = state(&env);
    let output = run(&env, "999TB", "1B", Some(&agent));
    assert_eq!(state(&env), before);
    assert!(marker.exists());
    assert!(
        output.contains("would move") && !output.contains("would delete"),
        "{output}"
    );
}

#[test]
fn a_healthy_dry_run_does_not_propose_actions() {
    let env = Env::new();
    env.file("dir/data", 10);
    let before = state(&env);
    let output = dry(&env, "2B", "1B");
    assert_eq!(state(&env), before);
    assert!(!output.contains("janise: would"), "{output}");
}
