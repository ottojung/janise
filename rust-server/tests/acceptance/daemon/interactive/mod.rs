mod choices;
mod maintenance;
mod pressure;
mod stops;

use super::{Env, JANISE, fixture, wasm};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn answer(env: &Env, input: &str, extra: &[&str]) -> String {
    let home = env.temp.path();
    let mut run = Command::new(JANISE)
        .args(["run", "--interactive", "--mode", "critical"])
        .args(extra)
        .env("XDG_CONFIG_HOME", home.join("config"))
        .env("XDG_DATA_HOME", home.join("data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    run.stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = run.wait_with_output().unwrap();
    assert!(output.status.success(), "{:?}", output);
    String::from_utf8(output.stdout).unwrap()
}

fn subpath() -> Env {
    let env = fixture("5 minutes");
    env.file("scope/cache/out", 10);
    env.file("scope/other", 10);
    env.register(
        "scope",
        &wasm::prints(r#"{"subpath":"cache/out","permanent_loss":"NONE","recovery_seconds":0}"#),
        &[],
    );
    env
}
