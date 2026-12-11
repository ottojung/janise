mod timeout;

use super::support::{Env, Fake, Temp, wasm};

#[test]
fn a_failed_deletion_does_not_stop_collection() {
    let env = Env::new();
    env.file("a", 1);
    env.file("b", 100);
    env.file("c", 100);
    let (marker, a) = (env.temp.path().join("done"), env.at("a"));
    let agent = format!(
        "cat >/dev/null; [ -e '{0}' ] && exit 1; touch '{0}'; rm '{1}'\necho '{{\"delete\": \"{1}\"}}'",
        marker.display(),
        a.display()
    );
    let mut config = env.config(1000, 750, 500);
    env.logging(&mut config);
    config.agent_script = Some(env.script("agent", &agent));
    env.wake(&Fake::new(&env, 900), &config);
    assert_eq!(env.deleted(), ["b"]);
    assert!(env.at("c").exists());
}

#[test]
fn failing_hooks_do_not_stop_collection() {
    let env = Env::new();
    env.file("h/data", 100);
    env.file("x", 100);
    let failing = env.script("failing", "exit 1");
    let failing = failing.to_str().unwrap();
    let scripts = [
        "--notification-script",
        failing,
        "--warning-script",
        failing,
    ];
    env.register("h", &wasm::value("NONE", "0"), &scripts);
    env.register("x", &wasm::value("NONE", "0"), &scripts);
    let mut config = env.config(1000, 650, 300);
    config.notification_script = Some(failing.into());
    env.wake(&Fake::new(&env, 600), &config);
    assert!(!env.at("h").exists() && !env.at("x").exists());
}
