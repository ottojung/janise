use super::{Env, Fake, dry, state};
use janise::collect::dry_run;

#[test]
fn a_light_dry_run_consults_the_agent_until_the_estimate_reaches_the_light_limit() {
    let env = Env::new();
    for name in ["a", "b", "c", "d"] {
        env.file(name, 100);
    }
    let log = env.temp.path().join("agent.log");
    let (root, log_path) = (env.root.display(), log.display());
    let answer =
        format!(r#"{{"delete":"{root}/d","warn":[{{"path":"{root}/c","reason":"too big"}}]}}"#);
    let agent = env.script(
        "agent",
        &format!("cat >> '{log_path}'; echo >> '{log_path}'; echo '{answer}'"),
    );
    let mut config = env.config(1000, 750, 550);
    config.agent_script = Some(agent);
    let before = state(&env);
    dry_run(&Fake::new(&env, 1000), &config, &env.paths);
    assert_eq!(state(&env), before);
    let calls = std::fs::read_to_string(&log).unwrap();
    let calls: Vec<&str> = calls.lines().collect();
    assert_eq!(calls.len(), 2);
    assert!(calls[0].contains(&format!("{root}/d\"")));
    assert!(!calls[1].contains(&format!("{root}/d\"")));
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
