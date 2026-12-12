use super::{Env, Topology, wasm};

#[test]
fn a_mount_valuation_can_narrow_to_one_path_without_widening() {
    let env = Env::new();
    for path in [
        "m/nested/remove",
        "m/nested/keep",
        "m/other",
        "m/protected/data",
    ] {
        env.file(path, 20);
    }
    let rule = r#"{"subpath":"nested/remove","permanent_loss":"NONE","recovery_seconds":0}"#;
    env.register("m", &wasm::prints(rule), &[]);
    env.register("m/protected", &wasm::infinite(), &[]);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("m", 2, false, 0)]);
    let mut config = env.config(3000, 2000, 1000);
    env.logging(&mut config);
    env.wake(&world, &config);
    assert_eq!(env.deleted(), ["m/nested/remove"]);
    for path in ["m/nested/keep", "m/other", "m/protected/data"] {
        assert!(env.at(path).exists(), "{path}");
    }
}
