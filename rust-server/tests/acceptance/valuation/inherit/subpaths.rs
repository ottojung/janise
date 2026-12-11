use super::{Env, Fake, wasm};

fn proposal(path: &str) -> Vec<u8> {
    wasm::prints(
        &serde_json::json!({
            "subpath": path, "permanent_loss": "NONE", "recovery_seconds": 0,
        })
        .to_string(),
    )
}

#[test]
fn deletes_only_the_proposed_descendant() {
    let env = Env::new();
    env.file("scope/cache/out", 10);
    env.file("scope/keep", 10);
    env.register("scope", &proposal("cache/out"), &[]);
    let mut config = env.config(3000, 2000, 1000);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    assert_eq!(env.deleted(), ["scope/cache/out"]);
    assert!(env.at("scope/cache").is_dir() && env.at("scope/keep").exists());
}

#[test]
fn proposals_cannot_escape_or_cross_registrations() {
    for subpath in [
        "../outside",
        "%2e%2e/outside",
        "protected/data",
        "link/data",
    ] {
        let env = Env::new();
        env.file("scope/ordinary", 10);
        env.file("zzz-negligible", 10);
        env.register("zzz-negligible", &wasm::value("NONE", "0"), &[]);
        env.file("scope/protected/data", 10);
        env.file("outside/data", 10);
        std::os::unix::fs::symlink(env.at("outside"), env.at("scope/link")).unwrap();
        env.register("outside", &wasm::infinite(), &[]);
        env.register("scope/protected", &wasm::infinite(), &[]);
        env.register("scope", &proposal(subpath), &[]);
        let mut config = env.config(3000, 2000, 1000);
        env.logging(&mut config);
        env.wake(&Fake::new(&env, 0), &config);
        assert!(env.at("outside/data").exists() && env.at("scope/protected/data").exists());
        assert_eq!(
            env.deleted().first().map(String::as_str),
            Some("zzz-negligible")
        );
        assert!(env.deleted().len() > 1);
    }
}
