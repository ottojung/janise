use super::{Env, Fake, RunOptions, run_wake, wasm};

#[test]
fn recent_regeneration_loses_to_equally_costly_cold_data() {
    let env = Env::new();
    env.file("a", 100);
    let config = env.config(800, 550);
    env.register("a", &wasm::value("NONE", "0"), &[]);
    run_wake(
        &Fake::new(&env, 0),
        &config,
        &env.paths,
        RunOptions {
            one: true,
            ..Default::default()
        },
    );
    env.file("a", 100);
    env.file("b", 100);
    env.register("b", &wasm::value("NONE", "0"), &[]);
    run_wake(
        &Fake::new(&env, 0),
        &config,
        &env.paths,
        RunOptions {
            one: true,
            ..Default::default()
        },
    );
    assert!(env.at("a").exists() && !env.at("b").exists());
}
