use super::{Fake, JANISE, delete, light, wasm};
use janise::hooks::WARNING_PREFIX;

#[test]
fn emergency_collection_does_not_consult_the_agent() {
    let (env, mut config) = light("");
    let marker = env.temp.path().join("consulted");
    let agent = format!("touch '{}'; echo '{{\"abstain\": true}}'", marker.display());
    config.agent_script = Some(env.script("marking", &agent));
    config.space_limit_light = 450;
    config.space_limit_emergency = 420;
    env.wake(&Fake::new(&env, 700), &config);
    assert_eq!(env.deleted(), ["a"]);
    assert!(!marker.exists());
}

#[test]
fn a_registration_completed_before_deletion_is_respected() {
    let (env, mut config) = light("");
    let module = env.temp.path().join("infinite.wasm");
    std::fs::write(&module, wasm::infinite()).unwrap();
    let home = env.temp.path().display();
    let (marker, b) = (format!("{home}/registered"), env.at("b"));
    let register = format!(
        "if [ ! -e {marker} ]; then touch {marker}; XDG_DATA_HOME={home}/data \
         {JANISE} register --path {} --valuation {}; fi\n{}",
        b.display(),
        module.display(),
        delete(&env, "b")
    );
    config.agent_script = Some(env.script("registering", &register));
    env.wake(&Fake::new(&env, 900), &config);
    assert_eq!(env.deleted(), ["a"]);
    assert!(b.exists());
}

#[test]
fn an_agent_warning_reaches_each_path_once_per_wake_up() {
    let (env, mut config) = light("");
    let root = env.root.display();
    let answer =
        format!(r#"{{"delete": "{root}/c", "warn": [{{"path": "{root}/b", "reason": "big"}}]}}"#);
    let agent = format!("cat >/dev/null; echo '{answer}'");
    config.agent_script = Some(env.script("insistent", &agent));
    env.wake(&Fake::new(&env, 900), &config);
    let deleted = env.deleted();
    assert_eq!(deleted.len(), 2);
    assert!(deleted[0] == "c" && deleted[1].starts_with(WARNING_PREFIX));
    assert!(env.at("a").exists() && env.at("b").exists());
}
