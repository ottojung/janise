use super::{Env, Fake, payload, wasm};

#[test]
fn blocked_payload_does_not_count_as_reclaimable_bin_space() {
    let env = Env::new();
    env.file("staged", 100);
    env.file("live", 100);
    env.register("staged", &wasm::value("NONE", "0"), &[]);
    env.register("live", &wasm::infinite(), &[]);
    let config = env.config(850, 550);
    env.wake(&Fake::new(&env, 900), &config);
    let target = payload(&env, "staged");
    let db = janise::registry::open(&env.paths.registry()).unwrap();
    db.execute("UPDATE deletion SET blocked=1", []).unwrap();
    env.register("live", &wasm::value("NONE", "0"), &[]);
    // Actual 750, ordinary bin credit 100 would already meet the 850 target.
    env.wake(&Fake::new(&env, 950), &config);
    assert!(target.exists() && !env.at("live").exists());
}
