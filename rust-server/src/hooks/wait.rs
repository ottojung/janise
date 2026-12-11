use std::io::Read;
use std::process::{Child, ChildStdout, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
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

/// Read up to one byte past `limit` from `pipe` on a thread, then close it.
pub fn drain(pipe: Option<ChildStdout>, limit: u64) -> Receiver<Vec<u8>> {
    let (send, receive) = channel();
    std::thread::spawn(move || {
        let mut output = Vec::new();
        pipe.map(|pipe| pipe.take(limit + 1).read_to_end(&mut output));
        send.send(output)
    });
    receive
}
