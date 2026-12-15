//! The agent names candidates whose paths are not valid UTF-8 by their encoding.

use super::{Fake, light};

#[test]
fn the_agent_names_raw_candidates_by_their_encoding() {
    let (env, mut config) = light("");
    for name in [&b"x\xFF"[..], b"x\xFE"] {
        std::fs::write(env.raw(name), [b'x'; 100]).unwrap();
    }
    let (input, root) = (env.temp.path().join("input"), env.root.display());
    let answer = format!(r#"{{"delete": ["{root}/x%FF"]}}"#);
    let (input, abstain) = (input.display(), r#"{"abstain": true}"#);
    let agent =
        format!("[ -e '{input}' ] && echo '{abstain}' && exit; cat > '{input}'; echo '{answer}'");
    config.agent_script = Some(env.script("raw", &agent));
    env.wake(&Fake::new(&env, 1140), &config);
    assert!(!env.raw(b"x\xFF").exists() && env.raw(b"x\xFE").exists());
    let sent = std::fs::read_to_string(input.to_string()).unwrap();
    assert!(
        sent.contains("/x%FF\"") && sent.contains("/x%FE\""),
        "{sent}"
    );
}
