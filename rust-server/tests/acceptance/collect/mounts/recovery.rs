use super::{Env, Topology, wasm};
use janise::registry;
use std::os::unix::fs::MetadataExt;

#[test]
fn a_bin_with_an_unavailable_cleanup_boundary_keeps_its_record() {
    let env = Env::new();
    let path = env.at("old-bin");
    registry::record_bin(&env.paths.registry(), &path).unwrap();
    env.file("old-bin/mounted/data", 10);
    let meta = std::fs::metadata(&path).unwrap();
    registry::identify_bin(&env.paths.registry(), &path, (meta.dev(), meta.ino())).unwrap();
    env.register("", &wasm::infinite(), &[]);
    let world = Topology::new(
        &env,
        &[("", 1, false, 5000), ("old-bin/mounted", 2, false, 0)],
    );
    env.wake(&world, &env.config(3000, 2000, 1000));
    assert!(env.at("old-bin/mounted/data").exists());
    let db = registry::open_read_only(&env.paths.registry()).unwrap();
    assert_eq!(registry::bins(&db).unwrap().len(), 1);
}
