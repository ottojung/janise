use super::{Env, Fake, wasm};
use janise::hooks::WARNING_FILE;
use janise::registry;

#[test]
fn only_exhausting_instructions_deletes_a_stored_module() {
    let env = Env::new();
    for path in ["e/f/data", "e/f/g/data", "e/h/data", "e/c/data"] {
        env.file(path, 10);
    }
    let original = env.register("e/f", &wasm::spin(), &[]);
    env.register("e", &wasm::value("MAJOR", "0"), &[]);
    env.register("e/f/g", &wasm::value("NONE", "0"), &[]);
    env.register("e/h", &wasm::grows(128, &wasm::json("NONE", "0")), &[]);
    env.register("e/c", &wasm::prints(&"x".repeat(200)), &[]);
    let mut config = env.config(3000, 2000, 1000);
    config.valuation_instruction_limit = 10_000_000;
    config.valuation_memory_limit = 64_000_000;
    config.output_limit = 100;
    env.wake(&Fake::new(&env, 2500), &config);
    let items = registry::read(&env.paths.registry()).unwrap();
    let module = |path| items.iter().find(|i| i.path == env.at(path)).unwrap();
    assert!(!module("e/f").valuation_module().exists());
    for kept in ["e", "e/h", "e/c"] {
        assert!(module(kept).valuation_module().exists(), "{kept}");
    }
    assert!(original.exists() && env.at("e/f/data").exists());
    let warning = std::fs::read_to_string(env.at("e/f").join(WARNING_FILE)).unwrap();
    assert!(warning.contains("10000000 units of metered WebAssembly work"));
}
