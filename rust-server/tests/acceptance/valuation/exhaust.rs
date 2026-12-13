use super::{Env, Fake, wasm};
use janise::collect::{RunOptions, run_wake};
use janise::registry;

#[test]
fn every_failed_valuation_deletes_its_stored_module() {
    let env = Env::new();
    for path in ["e/f/data", "e/f/g/data", "e/h/data", "e/c/data"] {
        env.file(path, 10);
    }
    let original = env.register_failing("e/f", &wasm::spin());
    env.register("e", &wasm::value("MAJOR", "0"), &[]);
    env.register("e/f/g", &wasm::value("NONE", "5"), &[]);
    env.register_failing("e/h", &wasm::grows(128, &wasm::json("NONE", "0")));
    env.register_failing("e/c", &wasm::prints(&"x".repeat(200)));
    let mut config = env.config(2000, 1000);
    config.valuation_instruction_limit = 10_000_000;
    config.valuation_memory_limit = 64_000_000;
    config.output_limit = 100;
    run_wake(
        &Fake::new(&env, 1500),
        &config,
        &env.paths,
        RunOptions {
            one: true,
            ..RunOptions::default()
        },
    );
    let items = registry::load(&env.paths.registry()).unwrap();
    let module = |path| items.iter().find(|i| i.path == env.at(path)).unwrap();
    for failed in ["e/f", "e/h", "e/c"] {
        assert!(!module(failed).valuation_module().exists(), "{failed}");
    }
    for kept in ["e", "e/f/g"] {
        assert!(module(kept).valuation_module().exists(), "{kept}");
    }
    assert!(original.exists() && env.at("e/f/data").exists());
}
