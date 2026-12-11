use super::{Env, Topology, wasm};

#[test]
fn shared_mounts_share_one_budget_and_dry_estimates_are_per_pool() {
    let env = Env::new();
    for name in ["a/one", "b/two", "c/three", "c/four"] {
        env.file(name, 100);
    }
    env.register("", &wasm::value("NONE", "0"), &[]);
    let entries = [
        ("", 1, true, 5000),
        ("a", 2, false, 850),
        ("b", 2, false, 850),
        ("c", 3, false, 850),
    ];
    let world = Topology::new(&env, &entries);
    let config = env.config(1000, 750, 550);
    janise::collect::dry_run(&world, &config, &env.paths);
    assert_eq!(world.fake.sizes.get(), 2);
    assert!(!env.at("a/.janise-bin").exists());
    assert!(
        ["a/one", "b/two", "c/three", "c/four"]
            .iter()
            .all(|p| env.at(p).exists())
    );
    env.wake(&world, &config);
    assert_eq!(
        ["a/one", "b/two"]
            .iter()
            .filter(|p| env.at(p).exists())
            .count(),
        1
    );
    assert_eq!(
        ["c/three", "c/four"]
            .iter()
            .filter(|p| env.at(p).exists())
            .count(),
        1
    );
}
