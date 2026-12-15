mod choice;
mod failed;
mod order;
mod plan;
mod raw;

use super::support::{Env, Fake, JANISE, wasm};
use janise::config::Config;

/// Files a, b and c in light pressure that one deletion relieves.
pub fn light(agent: &str) -> (Env, Config) {
    let env = Env::new();
    for name in ["a", "b", "c"] {
        env.file(name, 100);
    }
    let mut config = env.config(650, 500);
    env.logging(&mut config);
    config.agent_script = Some(env.script("agent", &format!("cat >/dev/null\n{agent}")));
    (env, config)
}

pub fn delete(env: &Env, name: &str) -> String {
    format!(r#"echo '{{"delete": ["{}"]}}'"#, env.at(name).display())
}
