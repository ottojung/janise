use super::{Env, Fake, payload, wasm};
use janise::collect::World;

#[test]
fn purging_uses_real_pressure_and_stops_after_it_recovers() {
    let env = Env::new();
    for file in ["low", "high", "live"] {
        env.file(file, 100);
    }
    env.register("low", &wasm::value("MINOR", "0"), &[]);
    env.register("high", &wasm::value("MAJOR", "0"), &[]);
    env.register("live", &wasm::infinite(), &[]);
    let config = env.config(1000, 740, 550);
    env.wake(&Fake::new(&env, 900), &config);
    let (low, high) = (payload(&env, "low"), payload(&env, "high"));
    env.register("live", &wasm::value("NONE", "0"), &[]);
    let world = Fake::new(&env, 840);
    assert_eq!(world.available(&env.root).unwrap(), 540);
    env.wake(&world, &config);
    assert_eq!(world.available(&env.root).unwrap(), 640);
    assert!(!low.exists() && high.exists() && env.at("live").exists());
}
