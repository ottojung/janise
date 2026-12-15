mod changed;
mod credit;
use super::{Env, Fake, payload, wasm};
use changed::Changed;
use std::cell::Cell;

#[test]
fn unsuccessful_bin_purge_does_not_authorize_unbinned_deletion() {
    let env = Env::new();
    env.file("staged", 100);
    env.file("live", 100);
    env.register("staged", &wasm::value("MAJOR", "0"), &[]);
    env.register("live", &wasm::infinite(), &[]);
    let config = env.config(850, 550);
    env.wake(&Fake::new(&env, 900), &config);
    let target = payload(&env, "staged");
    env.register("live", &wasm::value("NONE", "0"), &[]);
    let world = Changed {
        fake: Fake::new(&env, 0),
        target: &target,
        changed: Cell::new(false),
    };
    env.wake(&world, &config);
    assert!(world.changed.get() && target.exists() && env.at("live").exists());
    let db = janise::registry::open_read_only(&env.paths.registry()).unwrap();
    let rows = janise::registry::history::read(&db).unwrap();
    assert!(
        rows.iter()
            .any(|e| e.payload == target && e.blocked && e.ended_at.is_none())
    );
}
