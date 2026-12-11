mod subpaths;

use super::{Env, Fake, wasm};

#[test]
fn nested_registrations_override_ancestors_at_any_depth() {
    let env = Env::new();
    for file in ["a/x", "a/b/y", "a/b/c/z"] {
        env.file(file, 10);
    }
    env.register("a", &wasm::value("MAJOR", "0"), &[]);
    env.register("a/b", &wasm::infinite(), &[]);
    env.register("a/b/c", &wasm::value("NONE", "0"), &[]);
    let mut config = env.config(3000, 2000, 1000);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    assert_eq!(env.deleted(), ["a/b/c", "a/x"]);
    assert!(env.at("a/b/y").exists());
}

#[test]
fn failed_valuations_are_deleted_and_count_as_unknown_whatever_their_ancestors() {
    let env = Env::new();
    for file in ["p/q/f", "m/n/f", "u/f", "z"] {
        env.file(file, 10);
    }
    env.register("p", &wasm::infinite(), &[]);
    env.register_failing("p/q", &wasm::broken());
    env.register("m", &wasm::value("MINOR", "60"), &[]);
    env.register_failing("m/n", &wasm::prints("not json"));
    env.register_failing("u", &wasm::spin());
    let mut config = env.config(3000, 2000, 1000);
    config.valuation_instruction_limit = 10_000;
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    let mut deleted = env.deleted();
    deleted.sort();
    assert_eq!(deleted, ["m/n", "p/q", "u", "z"]);
    let notice = std::fs::read_to_string(env.at("p/q/JANISE_NOTISE.md")).unwrap();
    assert!(
        notice.contains("p/q failed, so its permanent loss is UNKNOWN"),
        "{notice}"
    );
    let items = janise::registry::load(&env.paths.registry()).unwrap();
    let missing = items.iter().filter(|i| !i.valuation_module().exists());
    let missing: Vec<_> = missing
        .map(|i| i.path.strip_prefix(&env.root).unwrap())
        .collect();
    assert_eq!(missing, ["m/n", "p/q", "u"].map(std::path::Path::new));
}
