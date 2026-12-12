use super::{answer, subpath, wasm};
use janise::registry;
use std::os::unix::fs::MetadataExt;

#[test]
fn cannot_approve_a_parent_with_a_protected_registration() {
    let env = subpath();
    env.file("scope/protected/data", 10);
    env.register("scope/protected", &wasm::infinite(), &[]);
    let log = answer(&env, "3\n4\n", &[]);
    assert!(log.contains("Whole parent path unavailable"));
    assert!(env.at("scope/cache/out").exists() && env.at("scope/protected/data").exists());
}

#[test]
fn stop_or_eof_does_not_clean_candidates_or_old_bins() {
    let env = subpath();
    env.file(".janise-bin/leftover", 10);
    let bin = env.at(".janise-bin");
    let meta = bin.metadata().unwrap();
    let db = env.paths.registry();
    registry::record_bin(&db, &bin).unwrap();
    registry::identify_bin(&db, &bin, (meta.dev(), meta.ino())).unwrap();
    for input in ["4\n", ""] {
        let log = answer(&env, input, &[]);
        assert!(log.contains("Janise selected"), "{log}");
        assert!(env.at("scope/cache/out").exists() && env.at("junk/data").exists());
        assert!(env.at(".janise-bin/leftover").exists());
    }
}

#[test]
fn interactive_dry_run_applies_choices_only_to_the_preview() {
    let env = subpath();
    let log = answer(&env, "3\n", &["--dry", "--one"]);
    assert!(log.contains("would delete") && log.contains("Operator approved"));
    assert!(env.at("scope/cache/out").exists() && env.at("scope/other").exists());
    assert!(!env.at(".janise-bin").exists());
}

#[test]
fn interactive_daemon_is_rejected() {
    let env = subpath();
    let output = env.janise(&["run", "--interactive", "--daemon"]);
    assert!(!output.status.success());
    assert!(env.at("scope/cache/out").exists());
}
