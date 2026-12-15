use super::support::{Env, Fake, wasm};
use janise::hooks::NOTICE_FILE;

mod dry;
mod history;
mod incomplete;
mod mounts;
mod retention;
mod staged;
mod sweeps;
mod yield_selection;

#[test]
fn collection_stops_once_the_light_limit_is_reached() {
    let env = Env::new();
    for name in ["a", "b", "c", "d"] {
        env.file(name, 100);
    }
    let mut config = env.config(750, 550);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 900), &config);
    assert_eq!(env.deleted(), ["a", "b", "c"]);
    assert!(env.at("d").exists());
}

#[test]
fn infinitely_valued_candidates_survive_emergency_collection() {
    let env = Env::new();
    env.file("keep/data", 100);
    env.file("gone/data", 100);
    env.register("keep", &wasm::infinite(), &[]);
    let mut config = env.config(750, 550);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    assert_eq!(env.deleted(), ["gone"]);
    assert!(env.at("keep/data").exists());
    let notice = std::fs::read_to_string(env.at("gone").join(NOTICE_FILE)).unwrap();
    assert!(notice.contains("No registration applies to it"));
}
