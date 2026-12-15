use super::{Fake, light};

#[test]
fn failed_advisor_is_not_restarted_for_every_action_in_a_sweep() {
    let (env, mut config) = light("");
    config.space_limit_light = 750;
    let calls = env.temp.path().join("calls");
    config.agent_script = Some(env.script(
        "fail",
        &format!("cat >/dev/null; echo x >> '{}'; exit 1", calls.display()),
    ));
    env.wake(&Fake::new(&env, 850), &config);
    assert_eq!(env.deleted().len(), 2);
    assert_eq!(std::fs::read_to_string(calls).unwrap().lines().count(), 1);
}
