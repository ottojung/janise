mod failure;
mod limits;
mod raw;
mod readonly;
use super::{Env, wasm};
use serde_json::Value;

fn query(env: &Env, args: &[&str]) -> Value {
    let output = env.janise(&[&["valuate"][..], args].concat());
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn nearest_registration_and_explicit_module_are_inspectable() {
    let env = Env::new();
    env.register("d", &wasm::value("MAJOR", "5"), &[]);
    let module = env.register("other", &wasm::value("NONE", "7"), &[]);
    let child = env.at("d/child");
    let path = child.to_str().unwrap();
    let value = query(&env, &[path]);
    assert_eq!(value["permanent_loss"], "MAJOR");
    assert_eq!(value["evaluated_path"], env.at("d").to_str().unwrap());
    assert_eq!(value["registration"], value["evaluated_path"]);
    let value = query(
        &env,
        &[
            path,
            "--module",
            module.to_str().unwrap(),
            "--instructions",
            "1000000",
        ],
    );
    assert_eq!(value["permanent_loss"], "NONE");
    assert_eq!(value["recovery_seconds"], 7.0);
    assert_eq!(value["evaluated_path"], path);
    assert!(value["registration"].is_null());
    let value = query(&env, &["--path", path, "--memory", "64MB"]);
    assert_eq!(value["permanent_loss"], "MAJOR");
    let value = query(&env, &[env.at("unregistered").to_str().unwrap()]);
    assert_eq!(value["permanent_loss"], "UNKNOWN");
    assert!(value["failure"].is_null());
}
