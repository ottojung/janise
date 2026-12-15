use super::{Env, Fake, wasm};

#[test]
fn deterministic_hints_reuse_ranking_but_revalue_each_target() {
    let env = Env::new();
    for name in ["a", "b", "c", "d", "e", "f"] {
        env.file(name, 100);
        env.register(name, &wasm::value("NONE", "5"), &[]);
    }
    let world = Fake::new(&env, 0);
    env.wake(&world, &env.config(800, 550));
    assert!(
        ["a", "b", "c", "d", "e", "f"]
            .iter()
            .all(|p| !env.at(p).exists())
    );
    assert_eq!(world.valuations.get(), 11);
}
