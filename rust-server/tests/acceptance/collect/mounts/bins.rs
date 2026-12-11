use super::{Env, Topology, wasm};
use janise::registry;
use std::os::unix::fs::MetadataExt;

fn bins(env: &Env) -> Vec<registry::Bin> {
    registry::bins(&registry::open_read_only(&env.paths.registry()).unwrap()).unwrap()
}

#[test]
fn bins_are_prepared_only_for_potentially_reclaimable_mounts() {
    let env = Env::new();
    env.file("child/data", 10);
    env.register("", &wasm::infinite(), &[]);
    env.register("child", &wasm::value("NONE", "0"), &[]);
    let world = Topology::new(&env, &[("", 1, false, 5000), ("child", 2, false, 5000)]);
    let config = env.config(3000, 2000, 1000);
    env.wake(&world, &config);
    let records = bins(&env);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].path.parent(), Some(env.at("child").as_path()));
    env.register("child", &wasm::infinite(), &[]);
    env.wake(&world, &config);
    assert!(bins(&env).is_empty());
}

#[test]
fn bin_recovery_removes_owned_and_absent_records_but_not_unrelated_data() {
    let env = Env::new();
    let db = env.paths.registry();
    for path in ["owned", "missing", "foreign"] {
        registry::record_bin(&db, &env.at(path)).unwrap();
    }
    env.file("owned/left", 10);
    let meta = std::fs::metadata(env.at("owned")).unwrap();
    registry::identify_bin(&db, &env.at("owned"), (meta.dev(), meta.ino())).unwrap();
    env.file("foreign/valuable", 10);
    env.register("", &wasm::infinite(), &[]);
    env.wake(
        &Topology::new(&env, &[("", 1, false, 5000)]),
        &env.config(3000, 2000, 1000),
    );
    assert!(!env.at("owned").exists());
    assert!(env.at("foreign/valuable").exists());
    let records = bins(&env);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].path, env.at("foreign"));
}
