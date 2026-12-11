use super::{Env, Fake, state, wasm};
use janise::collect::dry_run;

#[test]
fn the_dry_run_stops_when_its_estimate_reaches_the_light_limit() {
    let env = Env::new();
    for name in ["a", "b", "c", "d"] {
        env.file(name, 100);
        env.register(name, &wasm::value("NONE", "0"), &[]);
    }
    let before = state(&env);
    let world = Fake::new(&env, 1000);
    dry_run(&world, &env.config(1000, 750, 550), &env.paths);
    assert_eq!(state(&env), before);
    assert_eq!(world.counts(), [2, 0, 2]);
}
