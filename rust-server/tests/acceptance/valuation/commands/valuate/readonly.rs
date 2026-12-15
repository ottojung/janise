use super::{Env, wasm};
use janise::registry;
use serde_json::Value;

#[test]
fn inspecting_a_failed_module_preserves_it_and_reports_unknown() {
    let env = Env::new();
    env.register_failing("d", &wasm::broken());
    let before = registry::load(&env.paths.registry()).unwrap();
    let module = before[0].valuation_module();
    let bytes = std::fs::read(&module).unwrap();
    let output = env.janise(&["valuate", env.at("d").to_str().unwrap()]);
    assert!(!output.status.success());
    let result: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(result["permanent_loss"], "UNKNOWN");
    assert!(result["failure"].is_string());
    assert_eq!(std::fs::read(&module).unwrap(), bytes);
    assert_eq!(registry::load(&env.paths.registry()).unwrap(), before);
}
