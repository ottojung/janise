use super::fixture;

#[test]
fn dry_preview_logs_work_and_its_duration() {
    let env = fixture("3600 seconds");
    let run = env.janise(&["run", "--dry", "--one", "--without-agent"]);
    assert!(run.status.success());
    let logs = String::from_utf8(run.stderr).unwrap();
    for stage in [
        "discovering candidates under",
        "evaluating registration",
        "measuring allocated bin bytes for",
    ] {
        assert!(
            logs.lines()
                .any(|line| line.contains(stage) && line.contains("finished in")),
            "{logs}"
        );
    }
}
