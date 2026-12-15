mod plan;
mod recent;
use super::{Env, Fake, wasm};
use janise::collect::{RunOptions, run_wake};

#[test]
fn a_large_low_loss_candidate_is_not_hidden_behind_tiny_cheap_ones() {
    let env = Env::new();
    for i in 0..24 {
        let path = format!("a-{i:02}");
        env.file(&path, 1);
        env.register(&path, &wasm::value("NONE", "0"), &[]);
    }
    env.file("z-build", 10000);
    env.register("z-build", &wasm::value("NONE", "100"), &[]);
    env.file("valuable", 100000);
    env.register("valuable", &wasm::value("MAJOR", "0"), &[]);
    let world = Fake::new(&env, 115000);
    let config = env.config(20000, 10000);
    run_wake(
        &world,
        &config,
        &env.paths,
        RunOptions {
            one: true,
            ..Default::default()
        },
    );
    assert!(!env.at("z-build").exists());
    assert!(env.at("a-00").exists() && env.at("valuable").exists());
}
