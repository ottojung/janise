mod light;
use super::{Env, Topology, wasm};
use janise::collect::dry_run;

fn fixture() -> (Env, Topology) {
    let env = Env::new();
    env.file("m/ordinary", 200);
    env.file("m/nested/independent", 300);
    env.file("m/nested/protected", 100);
    env.register("m", &wasm::value("NONE", "0"), &[]);
    env.register("m/nested/independent", &wasm::value("MINOR", "1"), &[]);
    env.register("m/nested/protected", &wasm::infinite(), &[]);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("m", 2, false, 0)]);
    (env, world)
}

#[test]
fn a_retained_mount_batch_does_not_exclude_independent_descendants() {
    let (env, world) = fixture();
    env.wake(&world, &env.config(2000, 1000));
    assert!(!env.at("m/ordinary").exists());
    assert!(!env.at("m/nested/independent").exists());
    assert!(env.at("m/nested/protected").exists() && env.at("m").is_dir());
}

#[test]
fn a_dry_mount_batch_leaves_independent_descendants_eligible() {
    let (env, world) = fixture();
    dry_run(&world, &env.config(2000, 1000), &env.paths);
    assert_eq!(world.fake.sizes.get(), 2);
    assert!(env.at("m/ordinary").exists() && env.at("m/nested/independent").exists());
}
