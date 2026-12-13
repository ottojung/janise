//! The agent sees a failed registration's candidates as UNKNOWN, with the
//! registration and the failure, even under an infinite ancestor.

use super::{Fake, light, wasm};

#[test]
fn the_agent_sees_a_failed_registration_and_its_failure() {
    let (env, mut config) = light("");
    env.file("p/q/f", 10);
    env.register("p", &wasm::infinite(), &[]);
    env.register_failing("p/q", &wasm::broken());
    let input = env.temp.path().join("input");
    let agent = format!(
        "if [ ! -e '{}' ]; then cat > '{}'; else cat >/dev/null; fi; echo '{{\"abstain\": true}}'",
        input.display(),
        input.display()
    );
    config.agent_script = Some(env.script("record", &agent));
    env.wake(&Fake::new(&env, 900), &config);
    let sent: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(input).unwrap()).unwrap();
    let candidates = sent["candidates"].as_array().unwrap();
    let path = env.at("p/q").display().to_string();
    let q = candidates
        .iter()
        .find(|c| c["path"] == path.as_str())
        .unwrap();
    assert_eq!(q["registration"], path.as_str());
    assert_eq!(q["valuation"]["permanent_loss"], "UNKNOWN");
    assert!(q["failure"].as_str().unwrap().contains("failed"), "{q}");
    let a = candidates
        .iter()
        .find(|c| c["path"].as_str().unwrap().ends_with("/a"));
    assert_eq!(
        (
            a.unwrap()["registration"].is_null(),
            a.unwrap()["failure"].is_null()
        ),
        (true, true)
    );
}
