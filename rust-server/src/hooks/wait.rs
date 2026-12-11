use std::process::{Child, ExitStatus, Stdio};
use std::time::{Duration, Instant};

/// Poll until the child exits or the deadline passes.
pub fn wait(child: &mut Child, deadline: Instant) -> Option<ExitStatus> {
    loop {
        if let Ok(Some(status)) = child.try_wait() {
            return Some(status);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Kill the child's whole process group and reap the child.
pub fn kill_group(child: &mut Child) {
    // SAFETY: kill only signals the process group led by our child.
    unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL) };
    let _ = child.wait();
}

pub fn stdin(piped: bool) -> Stdio {
    if piped { Stdio::piped() } else { Stdio::null() }
}

pub fn stdout(captured: bool) -> Stdio {
    if captured {
        Stdio::piped()
    } else {
        Stdio::inherit()
    }
}
