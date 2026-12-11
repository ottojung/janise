use super::{Env, Topology, wasm};

#[test]
fn overlapping_mount_aliases_are_not_counted_twice() {
    let env = Env::new();
    env.file("a/tree/data", 100);
    env.file("b/data", 100);
    env.register("", &wasm::value("NONE", "0"), &[]);
    let mut world = Topology::new(
        &env,
        &[("", 1, true, 5000), ("a", 2, false, 0), ("b", 2, false, 0)],
    );
    world.mounts[2].source = env.at("a/tree");
    janise::collect::dry_run(&world, &env.config(1000, 750, 550), &env.paths);
    assert_eq!(world.fake.sizes.get(), 1);
    assert!(env.at("a/tree/data").exists() && env.at("b/data").exists());

    // Conflicting alias registrations cannot undermine the protected view.
    env.register("b", &wasm::infinite(), &[]);
    env.wake(&world, &env.config(1000, 750, 550));
    assert!(env.at("a/tree/data").exists() && env.at("b/data").exists());
}
