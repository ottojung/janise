mod changed;
mod failure;
use super::{Fake, JANISE, light, wasm};
use serde_json::json;

#[test]
fn a_multi_target_advisor_plan_is_revalidated_without_another_call() {
    let (env, mut config) = light("");
    config.space_limit_light = 750;
    let calls = env.temp.path().join("calls");
    let answer = json!({"delete":[env.at("b"),env.at("c")]});
    config.agent_script = Some(env.script(
        "plan",
        &format!(
            "cat >/dev/null; echo x >> '{}'; printf '%s' '{}'",
            calls.display(),
            answer
        ),
    ));
    env.wake(&Fake::new(&env, 850), &config);
    assert_eq!(env.deleted(), ["b", "c"]);
    assert_eq!(std::fs::read_to_string(calls).unwrap().lines().count(), 1);
}
