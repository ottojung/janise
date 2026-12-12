use super::{Env, Topology, wasm};
use janise::{collect::discover, registry};
use std::collections::HashSet;

#[test]
fn a_mount_is_discovered_once_before_its_nested_override() {
    let env = Env::new();
    for path in ["m/a", "m/b", "m/keep/data"] {
        env.file(path, 20);
    }
    env.register("m", &wasm::value("NONE", "1"), &[]);
    env.register("m/keep", &wasm::infinite(), &[]);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("m", 2, false, 0)]);
    let items = registry::load(&env.paths.registry()).unwrap();
    let targets = HashSet::from([env.at("m")]);
    let paths = |skipped: HashSet<_>| {
        discover(
            &env.root,
            &world.mounts,
            &targets,
            &HashSet::new(),
            &items,
            &skipped,
        )
        .into_iter()
        .map(|c| c.path)
        .collect::<Vec<_>>()
    };
    assert_eq!(paths(HashSet::new()), [env.at("m"), env.at("m/keep")]);
    assert_eq!(paths(HashSet::from([env.at("m")])), [env.at("m/keep")]);
    env.wake(&world, &env.config(3000, 2000, 1000));
    assert_eq!(world.fake.atimes.get(), 0);
    assert_eq!(world.fake.sizes.get(), 0);
    assert!(!env.at("m/a").exists() && !env.at("m/b").exists());
    assert!(env.at("m/keep/data").exists());
}
