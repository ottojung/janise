use super::wait::{kill_group, stdin, stdout, wait};
use std::ffi::OsString;
use std::io::{Read, Write};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// One external process: a hook, the agent, or a valuation's child process.
pub struct Invocation<'a> {
    pub program: &'a Path,
    pub args: Vec<OsString>,
    pub stdin: Option<Vec<u8>>,
    pub cwd: &'a Path,
    pub capture: bool,
    pub timeout: Duration,
}

/// Run in a fresh process group, draining stdout while it runs. On timeout,
/// or when a subprocess keeps stdout open past it, the group is killed.
pub fn run(call: Invocation) -> Result<(ExitStatus, Vec<u8>), String> {
    let name = call.program.display().to_string();
    let mut child = Command::new(call.program)
        .args(&call.args)
        .current_dir(call.cwd)
        .process_group(0)
        .stdin(stdin(call.stdin.is_some()))
        .stdout(stdout(call.capture))
        .spawn()
        .map_err(|e| format!("cannot start {name}: {e}"))?;
    if let (Some(data), Some(mut pipe)) = (call.stdin, child.stdin.take()) {
        std::thread::spawn(move || pipe.write_all(&data));
    }
    let (send, receive) = mpsc::channel();
    let pipe = child.stdout.take();
    std::thread::spawn(move || {
        let mut output = Vec::new();
        pipe.map(|mut pipe| pipe.read_to_end(&mut output));
        send.send(output)
    });
    let deadline = Instant::now() + call.timeout;
    let status = wait(&mut child, deadline);
    let left = deadline.saturating_duration_since(Instant::now());
    match status.map(|s| (s, receive.recv_timeout(left))) {
        Some((status, Ok(output))) => Ok((status, output)),
        _ => {
            kill_group(&mut child);
            let seconds = call.timeout.as_secs_f64();
            Err(format!("{name} timed out after {seconds} seconds"))
        }
    }
}
