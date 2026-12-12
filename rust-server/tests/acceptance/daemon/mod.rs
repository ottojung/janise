mod controls;
mod interactive;
mod progress;
mod runs;

use super::support::{Env, JANISE, wasm};
use runs::{Run, fixture, wait_until};

#[test]
fn live_run_collects_once_and_exits() {
    let env = fixture("3600 seconds");
    let mut run = Run::start(&env, &["run"]);
    assert!(wait_until(|| run
        .0
        .try_wait()
        .unwrap()
        .is_some_and(|s| s.success())));
    assert!(!env.at("junk/data").exists() && env.at("keep/data").exists());
}

#[test]
fn live_daemon_collects_and_excludes_other_live_runs() {
    let env = fixture("3600 seconds");
    let mut daemon = Run::start(&env, &["run", "--daemon"]);
    assert!(wait_until(|| !env.at("junk/data").exists()));
    assert!(daemon.0.try_wait().unwrap().is_none());
    let conflicting = env.janise(&["run"]);
    assert!(!conflicting.status.success());
    assert!(
        String::from_utf8_lossy(&conflicting.stderr).contains("another janise daemon is running")
    );
    assert!(env.at("keep/data").exists());
}

#[test]
fn dry_daemon_repeats_without_collecting() {
    let env = fixture("1 second");
    let _preview = Run::start(&env, &["run", "--dry", "--daemon"]);
    assert!(wait_until(|| {
        let output = std::fs::read_to_string(env.temp.path().join("output")).unwrap();
        output.matches("would delete").count() >= 2
    }));
    assert!(env.at("junk/data").exists() && env.at("keep/data").exists());
}
