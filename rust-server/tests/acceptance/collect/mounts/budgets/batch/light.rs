use super::{Env, Topology, wasm};

#[test]
fn low_loss_mount_contents_and_independent_regions_suffice_before_critical() {
    let env = Env::new();
    env.file("m/ordinary", 5000);
    env.file("m/nested/independent", 10000);
    env.file("m/nested/protected", 20000);
    env.file("m/critical", 100);
    env.register("m", &wasm::value("NONE", "0"), &[]);
    env.register("m/nested/independent", &wasm::value("MINOR", "1"), &[]);
    env.register("m/nested/protected", &wasm::infinite(), &[]);
    env.register("m/critical", &wasm::value("CRITICAL", "1"), &[]);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("m", 2, false, 60000)]);
    env.wake(&world, &env.config(38000, 10000));
    assert!(!env.at("m/ordinary").exists());
    assert!(!env.at("m/nested/independent").exists());
    assert!(env.at("m/nested/protected").exists() && env.at("m/critical").exists());
}

#[test]
fn an_existing_binned_child_does_not_block_fresh_mount_contents() {
    let env = Env::new();
    env.file("m/old", 10000);
    env.register("m", &wasm::value("NONE", "0"), &[]);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("m", 2, false, 60000)]);
    let config = env.config(55000, 1000);
    env.wake(&world, &config);
    assert!(!env.at("m/old").exists());
    env.file("m/old", 10000);
    env.file("m/fresh", 10000);
    env.wake(&world, &config);
    assert!(env.at("m/old").exists());
    assert!(!env.at("m/fresh").exists());
    let db = janise::registry::open_read_only(&env.paths.registry()).unwrap();
    let history = janise::registry::history::read(&db).unwrap();
    assert_eq!(
        history
            .iter()
            .filter(|e| e.original == env.at("m/old"))
            .count(),
        1
    );
}
