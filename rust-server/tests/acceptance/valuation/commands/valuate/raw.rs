use super::{Env, wasm};

#[test]
fn the_public_command_runs_modules_with_raw_output_and_explicit_limits() {
    let env = Env::new();
    let module = env.temp.path().join("module.wasm");
    std::fs::write(&module, wasm::prints("hello")).unwrap();
    let args = [
        "valuate",
        "--path",
        env.root.to_str().unwrap(),
        "--module",
        module.to_str().unwrap(),
        "--raw",
        "--root",
        env.root.to_str().unwrap(),
        "--instructions",
        "1000000",
        "--memory",
        "64MB",
        "--output",
        "5B",
        "--target-free",
        "2KB",
        "--timeout-ms",
        "1000",
    ];
    std::fs::remove_file(env.paths.config_file()).unwrap();
    let output = env.janise(&args);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, b"hello");
}
