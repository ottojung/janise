use super::{Env, Fake, payload, wasm};
use janise::collect::{RunOptions, dry_run, run_wake};

#[test]
fn emergency_purges_binned_values_first_even_when_live_has_less_value() {
    let env = Env::new();
    for file in ["low", "high", "live"] {
        env.file(file, 100);
    }
    env.register("low", &wasm::value("MINOR", "0"), &[]);
    env.register("high", &wasm::value("MAJOR", "0"), &[]);
    env.register("live", &wasm::infinite(), &[]);
    let config = env.config(1000, 800, 550);
    env.wake(&Fake::new(&env, 900), &config);
    let (low, high) = (payload(&env, "low"), payload(&env, "high"));
    env.register("live", &wasm::value("NONE", "0"), &[]);
    let world = Fake::new(&env, 0);
    dry_run(&world, &config, &env.paths);
    assert!(low.exists() && high.exists() && env.at("live").exists());
    let single = RunOptions {
        one: true,
        ..Default::default()
    };
    run_wake(&world, &config, &env.paths, single);
    assert!(!low.exists() && high.exists() && env.at("live").exists());
    run_wake(&world, &config, &env.paths, single);
    assert!(!high.exists() && env.at("live").exists());
}
