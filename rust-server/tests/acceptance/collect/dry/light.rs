use super::{Env, dry, run, state};

#[test]
fn a_light_dry_run_reports_agent_consultation_without_running_it() {
    let env = Env::new();
    env.file("a", 100);
    let marker = env.root.join("agent-called");
    let agent = env.script(
        "agent",
        &format!("touch '{}'; echo '{{\"abstain\": true}}'", marker.display()),
    );
    let before = state(&env);
    let output = run(&env, "1000TB", "999TB", "1B", Some(&agent));
    assert_eq!(state(&env), before);
    assert!(!marker.exists());
    assert!(output.contains("would consult an agent"), "{output}");
    assert!(
        output.contains(&format!("would delete {}/a (", env.root.display())),
        "{output}"
    );
}

#[test]
fn a_dry_run_in_the_warning_band_reports_the_forecast_warning() {
    let env = Env::new();
    env.file("dir/data", 10);
    let before = state(&env);
    let output = dry(&env, "1000TB", "2B", "1B");
    assert_eq!(state(&env), before);
    let root = env.root.display();
    let expected = format!("would warn {root}/dir: Janise may delete {root}/dir soon");
    assert!(output.contains(&expected), "{output}");
}
