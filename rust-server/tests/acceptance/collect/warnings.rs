use super::{Env, Fake, wasm};
use janise::hooks::warn;
use std::process::Command;
#[test]
fn the_warning_band_warns_only_directories_without_deleting() {
    let env = Env::new();
    env.file("dir/data", 100);
    env.file("file", 100);
    env.register("dir", &wasm::value("MAJOR", "null"), &[]);
    env.wake(&Fake::new(&env, 1000), &env.config(900, 700, 500));
    assert!(env.at("file").exists() && env.warnings("").is_empty());
    env.register("file", &wasm::infinite(), &[]);
    env.wake(&Fake::new(&env, 1000), &env.config(900, 700, 500));
    let warned = env
        .warnings("dir")
        .iter()
        .any(|w| w.contains("to the bin soon"));
    assert!(warned && env.at("dir/data").exists() && env.at("file").exists());
}

#[test]
fn default_warnings_accumulate_dated_without_duplicates() {
    let env = Env::new();
    env.file("dir/data", 1);
    let reasons = ["first reason", "second reason", "first reason"];
    let _ = reasons.map(|reason| warn(&env.at("dir"), None, reason, &env.config(3, 2, 1)));
    let today = Command::new("date")
        .args(["-u", "+Date: %Y-%m-%dT"])
        .output();
    let today = String::from_utf8(today.unwrap().stdout).unwrap();
    let mut bodies: Vec<String> = env
        .warnings("dir")
        .into_iter()
        .map(|warning| {
            let rest = warning.strip_prefix("# Janise warning\n\n").unwrap();
            let (date, body) = rest.split_once("\n\n").unwrap();
            assert!(date.starts_with(today.trim()) && date.len() == 26, "{date}");
            body.to_string()
        })
        .collect();
    bodies.sort();
    assert_eq!(bodies, ["first reason\n", "second reason\n"]);
}
