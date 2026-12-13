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
    env.wake(&Fake::new(&env, 825), &config);
    assert_eq!(env.deleted(), ["b", "a"]);
    assert!(env.at("c").exists());
}

#[test]
fn anything_without_an_eligible_recommendation_uses_the_builtin_ranking() {
    let oversized = r#"printf '%200s{"delete": "a"}' ''"#;
    for failing in ["exit 1", oversized, r#"echo '{"abstain": true}'"#] {
        let (env, mut config) = light(failing);
        config.output_limit = 100;
        env.wake(&Fake::new(&env, 900), &config);
        assert_eq!(env.deleted(), ["a"]);
        assert!(env.at("b").exists());
    }
}
