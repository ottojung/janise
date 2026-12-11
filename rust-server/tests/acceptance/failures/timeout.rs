use super::Temp;
use janise::hooks::{Invocation, run};
use std::time::{Duration, Instant};

#[test]
fn a_timed_out_hook_loses_its_whole_process_group() {
    let temp = Temp::new();
    let pid = temp.path().join("pid");
    let body = format!(
        "#!/bin/sh\nsleep 30 &\necho $! > '{}'\nwait\n",
        pid.display()
    );
    std::fs::write(temp.path().join("hook.sh"), body).unwrap();
    let start = Instant::now();
    let result = run(Invocation {
        program: "/bin/sh".as_ref(),
        args: vec![temp.path().join("hook.sh").into()],
        stdin: None,
        cwd: temp.path(),
        capture: Some(1000),
        timeout: Duration::from_millis(300),
    });
    assert!(result.is_err() && start.elapsed() < Duration::from_secs(3));
    let pid = std::fs::read_to_string(&pid).unwrap();
    let stat = format!("/proc/{}/stat", pid.trim());
    let gone = || std::fs::read_to_string(&stat).map_or(true, |s| s.contains(") Z "));
    let deadline = Instant::now() + Duration::from_secs(2);
    while !gone() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(gone());
}
