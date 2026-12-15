use super::{Env, wasm};

#[test]
fn explicit_module_failure_remains_a_structured_report() {
    let env = Env::new();
    let module = env.temp.path().join("module.wasm");
    std::fs::write(&module, wasm::spin()).unwrap();
    let output = env.janise(&[
        "valuate",
        env.root.to_str().unwrap(),
        "--module",
        module.to_str().unwrap(),
        "--instructions",
        "1",
    ]);
    assert!(!output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["permanent_loss"], "UNKNOWN");
    assert!(
        value["failure"]
            .as_str()
            .unwrap()
            .contains("metered WebAssembly")
    );
}
