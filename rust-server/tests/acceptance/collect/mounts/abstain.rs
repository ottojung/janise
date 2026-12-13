use super::{Env, Topology};

#[test]
fn an_invalid_decision_does_not_block_any_pool() {
    let env = Env::new();
    env.file("a/light", 20);
    env.file("z/emergency", 20);
    let world = Topology::new(
        &env,
        &[
            ("", 1, true, 5000),
            ("a", 2, false, 1520),
            ("z", 3, false, 0),
        ],
    );
    let mut config = env.config(3000, 2000, 1000);
    config.agent_script = Some(env.script("agent", "echo '{\"abstain\":true}'"));
    env.wake(&world, &config);
    assert!(!env.at("a/light").exists());
    assert!(!env.at("z/emergency").exists());
}
