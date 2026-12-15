use super::{Fake, json, light};
use super::{JANISE, wasm};
#[test]
fn a_plan_cannot_bypass_a_registration_changed_after_the_first_move() {
    let (env, mut config) = light("");
    config.space_limit_light = 750;
    let answer = json!({"delete":[env.at("b"),env.at("c")]});
    config.agent_script =
        Some(env.script("plan", &format!("cat >/dev/null; printf '%s' '{}'", answer)));
    let module = env.temp.path().join("protect.wasm");
    std::fs::write(&module, wasm::infinite()).unwrap();
    let home = env.temp.path().display();
    let notify = format!(
        "echo \"$3\" >> '{home}/deleted.log'\nif [ \"$3\" = '{}' ]; then XDG_DATA_HOME='{home}/data' XDG_CONFIG_HOME='{home}/config' '{}' register --path '{}' --valuation '{}'; fi",
        env.at("b").display(),
        JANISE,
        env.at("c").display(),
        module.display()
    );
    config.notification_script = Some(env.script("protect", &notify));
    env.wake(&Fake::new(&env, 850), &config);
    assert_eq!(env.deleted(), ["b", "a"]);
    assert!(env.at("c").exists());
}
