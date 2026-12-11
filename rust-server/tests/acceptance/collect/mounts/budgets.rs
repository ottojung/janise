use super::{Env, Topology};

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
