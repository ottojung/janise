use super::{Env, Fake, dry, state, wasm};
use janise::{collect::dry_run, registry};

#[test]
fn expired_registrations_do_not_partition_dry_run_candidates() {
    let env = Env::new();
    env.file("project/data", 10);
    env.register("project/old", &wasm::infinite(), &[]);
    let db = registry::open(&env.paths.registry()).unwrap();
    registry::retention::start(
        &db,
        &env.at("project/old"),
        registry::retention::now() - 2_000_000,
    )
    .unwrap();
    let before = state(&env);
    let output = dry(&env, "1000TB", "999TB", "998TB");
    assert_eq!(state(&env), before);
    let root = env.root.display();
    assert!(
        output.contains(&format!(
            "would remove the registration of {root}/project/old"
        )),
        "{output}"
    );
    assert!(
        output.contains(&format!("would delete {root}/project (")),
        "{output}"
    );
    assert!(
        !output.contains(&format!("would delete {root}/project/data (")),
        "{output}"
    );
}

#[test]
fn a_reported_failed_module_is_not_executed_again() {
    let env = Env::new();
    for name in ["a", "b", "c"] {
        env.file(name, 100);
    }
    env.register_failing("", &wasm::broken());
    let before = state(&env);
    let world = Fake::new(&env, 0);
    dry_run(&world, &env.config(1000, 750, 550), &env.paths);
    assert_eq!(state(&env), before);
    assert_eq!(world.valuations.get(), 1);
}
