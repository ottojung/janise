use super::{Env, answer, fixture, wasm};
use janise::collect::available;

fn healthy() -> Env {
    let env = fixture("5 minutes");
    env.write_config();
    assert!(available(&env.root).unwrap() > 3000);
    env.register("junk", &wasm::value("NONE", "0"), &[]);
    env.file("later/data", 10);
    env.register("later", &wasm::value("CRITICAL", "0"), &[]);
    env
}

#[test]
fn interactive_critical_continues_above_limits_until_only_infinite_items_remain() {
    let env = healthy();
    let ordinary = env.janise(&["run", "--mode", "critical", "--without-agent"]);
    assert!(ordinary.status.success());
    assert!(env.at("junk/data").exists() && env.at("later/data").exists());
    let output = answer(&env, "1\n1\n", &["--without-agent"]);
    assert_eq!(
        output.matches("bytes are available on ").count(),
        2,
        "{output}"
    );
    assert_eq!(output.matches("after deletion").count(), 2, "{output}");
    assert!(output.contains("no eligible candidates remain"), "{output}");
    assert!(!env.at("junk/data").exists() && !env.at("later/data").exists());
    assert!(env.at("keep/data").exists());
}

#[test]
fn break_still_stops_interactive_critical_above_limits() {
    let env = healthy();
    let output = answer(&env, "1\n4\n", &["--without-agent"]);
    assert_eq!(output.matches("after deletion").count(), 1, "{output}");
    assert!(!env.at("junk/data").exists() && env.at("later/data").exists());
    assert!(env.at("keep/data").exists());
}
