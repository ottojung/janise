use super::support::{Env, Fake, wasm};
use std::fs::{File, FileTimes};
use std::time::{Duration, SystemTime};

#[test]
fn nothing_is_measured_above_the_warning_limit() {
    let env = Env::new();
    env.file("r", 10);
    env.register("r", &wasm::value("NONE", "0"), &[]);
    let world = Fake::new(&env, 5000);
    env.wake(&world, &env.config(3000, 2000, 1000));
    assert_eq!(world.counts(), [0, 0, 0]);
    assert!(env.at("r").exists());
}

#[test]
fn a_known_lowest_candidate_needs_no_unrelated_valuation() {
    let env = Env::new();
    for name in ["a", "u", "v"] {
        env.file(name, 10);
    }
    env.register("a", &wasm::value("NONE", "0"), &[]);
    env.register("v", &wasm::value("NONE", "0"), &[]);
    let world = Fake::new(&env, 1505);
    env.wake(&world, &env.config(3000, 1485, 1000));
    assert_eq!(world.counts(), [0, 0, 0]);
    assert!(env.at("a").exists() && !env.at("u").exists() && env.at("v").exists());
    env.file("b", 10);
    env.register("b", &wasm::broken(), &[]);
    env.register("a", &wasm::broken(), &[]);
    let world = Fake::new(&env, 1505);
    env.wake(&world, &env.config(3000, 1485, 1000));
    assert_eq!(world.valuations.get(), 1);
    assert!(!env.at("a").exists() && env.at("b").exists());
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
    env.wake(&world, &env.config(3000, 1500, 1000));
    assert!(!env.at("t/old").exists() && env.at("t/new").exists());
    assert_eq!(world.counts(), [3, 2, 0]);
}
