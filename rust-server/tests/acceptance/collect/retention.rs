use super::{Env, Fake, NOTICE_FILE, wasm};
use janise::registry;
use std::time::Duration;

#[test]
fn a_deleted_path_keeps_its_registration_until_it_stays_idle_for_the_retention_period() {
    let env = Env::new();
    let names = ["idle", "active", "emptied", "vanished", "renewed"];
    for name in names {
        env.file(&format!("{name}/data"), 100);
        env.register(name, &wasm::value("NONE", "0"), &[]);
    }
    let mut config = env.config(1000, 750, 550);
    config.deleted_path_retention = Duration::from_secs(1);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    let stores: Vec<_> = registry::load(&env.paths.registry()).unwrap();
    let idle = Fake::new(&env, 1_000_000);
    env.wake(&idle, &config);
    let listing = String::from_utf8(env.janise(&["list"]).stdout).unwrap();
    assert!(listing.contains("/idle\n  store: ") && listing.contains("  deleted, idle since: 20"));
    env.file("active/new", 1);
    std::fs::remove_file(env.at("emptied").join(NOTICE_FILE)).unwrap();
    std::fs::remove_dir_all(env.at("vanished")).unwrap();
    env.register("renewed", &wasm::value("NONE", "0"), &[]);
    std::thread::sleep(Duration::from_millis(2100));
    env.wake(&idle, &config);
    let kept = registry::load(&env.paths.registry()).unwrap();
    let kept: Vec<_> = kept.iter().map(|i| i.path.clone()).collect();
    let expected = ["active", "emptied", "renewed", "vanished"].map(|n| env.at(n));
    assert_eq!(kept, expected);
    assert_eq!(stores[2].path, env.at("idle"));
    assert!(!stores[2].store.exists());
}
