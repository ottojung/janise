use super::{Config, Fake, delete, light, wasm};

#[test]
fn the_agent_chooses_among_eligible_candidates() {
    let (env, config) = light("");
    let config = Config {
        agent_script: Some(env.script("choose", &delete(&env, "b"))),
        ..config
    };
    env.wake(&Fake::new(&env, 900), &config);
    assert_eq!(env.deleted(), ["b"]);
    env.register("c", &wasm::infinite(), &[]);
    let refused = env.script("refused", &delete(&env, "c"));
    let config = Config {
        agent_script: Some(refused),
        ..config
    };
    env.wake(&Fake::new(&env, 800), &config);
    assert_eq!(env.deleted(), ["b", "a"]);
    assert!(env.at("c").exists());
}

#[test]
fn agent_failure_falls_back_and_abstention_deletes_nothing() {
    let (env, config) = light(r#"echo '{"abstain": true}'"#);
    env.wake(&Fake::new(&env, 900), &config);
    assert!(env.deleted().is_empty());
    let failing = env.script("failing", "exit 1");
    let config = Config {
        agent_script: Some(failing),
        ..config
    };
    env.wake(&Fake::new(&env, 900), &config);
    assert_eq!(env.deleted(), ["a"]);
}
