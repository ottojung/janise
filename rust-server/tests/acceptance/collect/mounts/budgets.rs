use super::{Env, Topology, wasm};

#[test]
fn collection_reaches_a_pressured_mount_beneath_a_healthy_root() {
    let env = Env::new();
    env.file("home/lubko/junk", 20);
    env.file("home/ordinary", 20);
    env.file("elsewhere", 20);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("home/lubko", 2, false, 0)]);
    env.wake(&world, &env.config(3000, 2000, 1000));
    assert!(env.at("home/ordinary").exists() && env.at("elsewhere").exists());
    assert!(!env.at("home/lubko/junk").exists());
}

#[test]
fn a_proposal_never_spends_another_mounts_budget() {
    let env = Env::new();
    env.file("scope/ordinary", 10);
    env.file("scope/mounted/data", 10);
    let json = r#"{"subpath":"mounted/data","permanent_loss":"NONE","recovery_seconds":0}"#;
    env.register("scope", &wasm::prints(json), &[]);
    let world = Topology::new(
        &env,
        &[("", 1, false, 0), ("scope/mounted", 2, false, 5000)],
    );
    let mut config = env.config(3000, 2000, 1000);
    env.logging(&mut config);
    env.wake(&world, &config);
    assert_eq!(env.deleted(), ["scope/ordinary"]);
    assert!(env.at("scope/mounted/data").exists());
}
