use super::support::{Env, Fake, wasm};
use janise::hooks::{NOTICE_FILE, warn};

#[test]
fn collection_stops_once_the_light_limit_is_reached() {
    let env = Env::new();
    for name in ["a", "b", "c", "d"] {
        env.file(name, 100);
    }
    let mut config = env.config(1000, 750, 550);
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
    let mut config = env.config(1000, 750, 550);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    assert_eq!(env.deleted(), ["gone"]);
    assert!(env.at("keep/data").exists());
    let notice = std::fs::read_to_string(env.at("gone").join(NOTICE_FILE)).unwrap();
    assert!(notice.contains("No registration values it"));
}

#[test]
fn the_warning_band_warns_without_deleting() {
    let env = Env::new();
    env.file("dir/data", 100);
    env.file("file", 100);
    env.register("file", &wasm::value("MAJOR", "null"), &[]);
    env.wake(&Fake::new(&env, 1000), &env.config(900, 700, 500));
    assert!(env.at("dir/data").exists() && env.at("file").exists());
    assert!(env.warnings("dir").iter().any(|w| w.contains("may delete")));
}

#[test]
fn default_warnings_keep_every_reason() {
    let env = Env::new();
    env.file("dir/data", 1);
    let config = env.config(3, 2, 1);
    for reason in ["first reason", "second reason"] {
        warn(&env.at("dir"), None, reason, &config);
    }
    let warnings = env.warnings("dir");
    let text = |reason| format!("# Janise warning\n\n{reason}\n");
    assert_eq!(warnings, [text("first reason"), text("second reason")]);
}
