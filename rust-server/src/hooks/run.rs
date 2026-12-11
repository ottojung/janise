use super::wait::{drain, kill_group, stdin, stdout, wait};
use std::ffi::OsString;
use std::io::Write;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

/// One external process: a hook, the agent, or a valuation's child process.
pub struct Invocation<'a> {
    pub program: &'a Path,
    pub args: Vec<OsString>,
    pub stdin: Option<Vec<u8>>,
    pub cwd: &'a Path,
    /// Capture at most this many bytes of stdout; more is a failure.
    pub capture: Option<u64>,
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
        .stdout(stdout(call.capture.is_some()))
        .spawn()
        .map_err(|e| format!("cannot start {name}: {e}"))?;
    if let (Some(data), Some(mut pipe)) = (call.stdin, child.stdin.take()) {
        std::thread::spawn(move || pipe.write_all(&data));
    }
    let limit = call.capture.unwrap_or(0);
    let receive = drain(child.stdout.take(), limit);
    let deadline = Instant::now() + call.timeout;
    let status = wait(&mut child, deadline);
    let left = deadline.saturating_duration_since(Instant::now());
    match status.map(|s| (s, receive.recv_timeout(left))) {
        Some((_, Ok(output))) if output.len() as u64 > limit => {
            kill_group(&mut child);
            Err(format!("{name} printed more than {limit} bytes"))
        }
        Some((status, Ok(output))) => Ok((status, output)),
        _ => {
            kill_group(&mut child);
            let seconds = call.timeout.as_secs_f64();
            Err(format!("{name} timed out after {seconds} seconds"))
        }
    }
}
