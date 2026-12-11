use super::{Env, Fake, NOTICE_FILE, wasm};
use janise::registry;
use std::time::Duration;

const DAY: i64 = 86_400;

/// Move every retention clock back, as if `days` had passed.
fn age(env: &Env, days: i64) {
    let database = rusqlite::Connection::open(env.paths.registry()).unwrap();
    let sql = "UPDATE registration SET idle_since = idle_since - ?1";
    database.execute(sql, [days * DAY]).unwrap();
}

/// The registered paths, in order.
fn kept(env: &Env) -> Vec<std::path::PathBuf> {
    let items = registry::load(&env.paths.registry()).unwrap();
    items.into_iter().map(|i| i.path).collect()
}

#[test]
fn a_deleted_path_keeps_its_registration_until_it_stays_idle_for_the_retention_period() {
    let env = Env::new();
    for name in [
        "active", "emptied", "idle", "renewed", "returned", "vanished",
    ] {
        env.file(&format!("{name}/data"), 100);
        env.register(name, &wasm::value("NONE", "0"), &[]);
    }
    let mut config = env.config(1000, 750, 550);
    config.deleted_path_retention = Duration::from_secs(10 * DAY as u64);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    let stores = registry::load(&env.paths.registry()).unwrap();
    let quiet = Fake::new(&env, 1_000_000);
    env.wake(&quiet, &config);
    let listing = String::from_utf8(env.janise(&["list"]).stdout).unwrap();
    assert!(listing.contains("/idle\n  store: ") && listing.contains("  deleted, idle since: 20"));
    for busy in ["active/new", "returned/new"] {
        env.file(busy, 1);
    }
    std::fs::remove_file(env.at("emptied").join(NOTICE_FILE)).unwrap();
    env.register("renewed", &wasm::value("NONE", "0"), &[]);
    env.wake(&quiet, &config);
    std::fs::remove_file(env.at("returned/new")).unwrap();
    std::fs::remove_dir_all(env.at("vanished")).unwrap();
    age(&env, 20);
    env.wake(&quiet, &config);
    let expected = ["active", "emptied", "renewed", "returned", "vanished"];
    assert_eq!(kept(&env), expected.map(|n| env.at(n)));
    assert_eq!(stores[2].path, env.at("idle"));
    assert!(!stores[2].store.exists());
    age(&env, 20);
    env.wake(&quiet, &config);
    let expected = ["active", "emptied", "renewed"];
    assert_eq!(kept(&env), expected.map(|n| env.at(n)));
}
