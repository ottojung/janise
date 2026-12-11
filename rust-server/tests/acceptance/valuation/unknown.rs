use super::{Env, Fake, wasm};

#[test]
fn a_missing_registration_is_unknown_loss_above_none_and_below_known_loss() {
    let env = Env::new();
    for name in ["m", "n", "r", "u"] {
        env.file(name, 10);
    }
    env.register("m", &wasm::value("MINOR", "0"), &[]);
    env.register("n", &wasm::value("NONE", "60"), &[]);
    env.register("r", &wasm::value("UNKNOWN", "60"), &[]);
    let mut config = env.config(3000, 2000, 1000);
    env.logging(&mut config);
    env.wake(&Fake::new(&env, 0), &config);
    assert_eq!(env.deleted(), ["n", "r", "u", "m"]);
}
