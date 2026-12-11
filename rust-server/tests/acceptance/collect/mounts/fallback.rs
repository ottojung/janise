use super::{Env, Topology, wasm};
use janise::registry;
use std::os::unix::fs::PermissionsExt;

#[test]
fn unwritable_mount_root_uses_a_sibling_bin() {
    let env = Env::new();
    env.file("mount/sub/data", 10);
    env.file("mount/sub/keep", 10);
    env.register("mount/sub/keep", &wasm::infinite(), &[]);
    let world = Topology::new(&env, &[("", 1, true, 5000), ("mount", 2, false, 0)]);
    let mount = env.at("mount");
    std::fs::set_permissions(&mount, std::fs::Permissions::from_mode(0o555)).unwrap();
    env.wake(&world, &env.config(3000, 2000, 1000));
    std::fs::set_permissions(&mount, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!env.at("mount/sub/data").exists());
    assert!(env.at("mount/sub/keep").exists());
    let db = registry::open_read_only(&env.paths.registry()).unwrap();
    let bins = registry::bins(&db).unwrap();
    assert_eq!(bins.len(), 1);
    // A privileged test runner may create the preferred mount-root bin.
    let parent = bins[0].path.parent().unwrap();
    assert!(parent == mount || parent == env.at("mount/sub"));
}

#[test]
fn a_file_mount_is_a_deletion_boundary() {
    let env = Env::new();
    env.file("parent/mounted-file", 10);
    env.file("parent/disposable", 10);
    let world = Topology::new(
        &env,
        &[("", 1, false, 0), ("parent/mounted-file", 2, true, 5000)],
    );
    env.wake(&world, &env.config(3000, 2000, 1000));
    assert!(env.at("parent/mounted-file").exists());
    assert!(!env.at("parent/disposable").exists());
}
