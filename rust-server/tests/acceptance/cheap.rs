use super::support::{Env, Fake, wasm};
use std::fs::{File, FileTimes};
use std::time::{Duration, SystemTime};

#[test]
fn collection_skips_candidate_work_at_or_above_the_light_limit() {
    let env = Env::new();
    env.file("r", 10);
    env.register("r", &wasm::value("NONE", "0"), &[]);
    for capacity in [2010, 2500] {
        let world = Fake::new(&env, capacity);
        env.wake(&world, &env.config(2000, 1000));
        assert_eq!(world.counts(), [0, 0, 0]);
        assert!(env.at("r").exists());
    }
}

#[test]
fn a_negligible_candidate_needs_no_later_valuation() {
    let env = Env::new();
    for name in ["a", "b", "c", "u"] {
        env.file(name, 10);
    }
    env.register("a", &wasm::value("MAJOR", "0"), &[]);
    env.register("b", &wasm::value("NONE", "0"), &[]);
    env.register("c", &wasm::value("NONE", "0"), &[]);
    let world = Fake::new(&env, 1505);
    env.wake(&world, &env.config(1475, 1000));
    assert_eq!(world.counts(), [2, 0, 0]);
    assert!(!env.at("b").exists());
    assert!(["a", "c", "u"].iter().all(|name| env.at(name).exists()));
}

#[test]
fn access_times_and_sizes_are_read_only_to_break_ties() {
    let env = Env::new();
    for name in ["t/new", "t/old", "v/one"] {
        env.file(name, 10);
    }
    let old = SystemTime::now() - Duration::from_secs(3600);
    let file = File::options().write(true).open(env.at("t/old")).unwrap();
    file.set_times(FileTimes::new().set_accessed(old)).unwrap();
    env.register("t/new", &wasm::value("MINOR", "5"), &[]);
    env.register("t/old", &wasm::value("MINOR", "5"), &[]);
    env.register("v", &wasm::value("MAJOR", "5"), &[]);
    let world = Fake::new(&env, 1525);
    env.wake(&world, &env.config(1500, 1000));
    assert!(!env.at("t/old").exists() && env.at("t/new").exists());
    assert_eq!(world.counts(), [3, 2, 0]);
}
