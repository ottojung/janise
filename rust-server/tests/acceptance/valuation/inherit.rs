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
fn failed_valuations_fall_through_to_the_nearest_valued_ancestor() {
    let env = Env::new();
    for file in ["p/q/f", "m/n/f", "u/f", "z"] {
        env.file(file, 10);
    }
    env.register("p", &wasm::infinite(), &[]);
    env.register("p/q", &wasm::broken(), &[]);
    env.register("m", &wasm::value("MINOR", "60"), &[]);
    env.register("m/n", &wasm::prints("not json"), &[]);
    env.register("u", &wasm::spin(), &[]);
    let mut config = env.config(3000, 2000, 1000);
    config.valuation_instruction_limit = 10_000;
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    assert_eq!(env.deleted(), ["u", "z", "m/n"]);
    assert!(env.at("p/q/f").exists());
}
