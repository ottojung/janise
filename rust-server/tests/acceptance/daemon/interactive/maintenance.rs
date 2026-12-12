use super::{answer, fixture, wasm};
use janise::registry;

#[test]
fn interactive_failures_leave_the_stored_valuation_in_place() {
    let env = fixture("5 minutes");
    env.file("broken/data", 10);
    env.register("broken", &wasm::value("NONE", "0"), &[]);
    let modules = registry::load(&env.paths.registry()).unwrap();
    let broken = modules
        .iter()
        .find(|item| item.path == env.at("broken"))
        .unwrap();
    let module = broken.valuation_module();
    std::fs::write(&module, wasm::broken()).unwrap();
    answer(&env, "4\n", &[]);
    assert!(module.exists() && env.at("broken/data").exists());
}
