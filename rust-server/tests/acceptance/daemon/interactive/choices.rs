use super::{answer, fixture, subpath, wasm};

#[test]
fn accepts_the_subpath_without_deleting_its_parent() {
    let env = subpath();
    let log = answer(&env, "yes\n", &["--one"]);
    assert!(log.contains("/scope/cache/out"));
    assert!(!env.at("scope/cache/out").exists());
    assert!(env.at("scope/other").exists() && env.at("junk/data").exists());
}

#[test]
fn skips_the_registration_not_just_the_first_region() {
    let env = fixture("5 minutes");
    env.file("scope/a/data", 10);
    env.file("scope/b/data", 10);
    env.file("scope/protected/data", 10);
    env.register("scope", &wasm::value("NONE", "0"), &[]);
    env.register("scope/protected", &wasm::infinite(), &[]);
    let log = answer(&env, "2\n1\n", &["--one"]);
    assert_eq!(log.matches("Janise selected").count(), 2, "{log}");
    assert!(log.contains("/scope/a") || log.contains("/scope/b"));
    assert!(env.at("scope/a/data").exists() && env.at("scope/b/data").exists());
    assert!(env.at("scope/protected/data").exists() && !env.at("junk/data").exists());
}

#[test]
fn can_approve_the_whole_parent_instead() {
    let env = subpath();
    let log = answer(&env, "3\n", &["--one"]);
    assert!(log.contains("Operator approved the whole parent path"));
    assert!(!env.at("scope/cache/out").exists() && !env.at("scope/other").exists());
    assert!(env.at("scope/JANISE_NOTISE.md").exists() && env.at("junk/data").exists());
}
