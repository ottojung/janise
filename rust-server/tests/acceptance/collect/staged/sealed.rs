use super::{Env, Fake, payload, wasm};
use janise::collect::{RunOptions, World, run_wake};
use std::{fs, os::unix::fs::PermissionsExt};

#[test]
fn emergency_drains_sealed_bin_directories_before_live_data() {
    let env = Env::new();
    env.file("sealed/inner/data", 10000);
    env.file("second", 10000);
    env.file("live", 10000);
    env.register("sealed", &wasm::value("MAJOR", "0"), &[]);
    env.register("second", &wasm::value("MINOR", "0"), &[]);
    env.register("live", &wasm::infinite(), &[]);
    let config = env.config(80000, 55000);
    env.wake(&Fake::new(&env, 90000), &config);
    let sealed = payload(&env, "sealed");
    let second = payload(&env, "second");
    for path in [sealed.join("inner"), sealed.clone()] {
        fs::set_permissions(path, fs::Permissions::from_mode(0o500)).unwrap();
    }
    env.register("live", &wasm::value("NONE", "0"), &[]);
    let world = Fake::new(&env, 60000);
    let single = RunOptions {
        one: true,
        ..Default::default()
    };
    run_wake(&world, &config, &env.paths, single);
    assert!(!second.exists() && sealed.exists() && env.at("live").exists());
    run_wake(&world, &config, &env.paths, single);
    assert!(!sealed.exists() && !second.exists());
    assert!(env.at("live").exists());
    assert!(world.available(&env.root).unwrap() > 45000);
}
