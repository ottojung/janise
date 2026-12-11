mod agent;
mod notice;
mod run;
mod wait;
mod warn;

pub use agent::{Answer, Choice, consult};
pub use notice::{NOTICE_FILE, global, notify};
pub use run::{Invocation, run};
use std::time::Duration;
pub use warn::{WARNING_FILE, warn};

/// Wall-clock limit for hooks, the agent and the valuation backstop.
pub const HOOK_TIMEOUT: Duration = Duration::from_secs(30);

/// Run and require a successful exit, returning captured stdout.
pub fn run_ok(call: Invocation) -> Result<Vec<u8>, String> {
    let program = call.program.display().to_string();
    match run(call)? {
        (status, output) if status.success() => Ok(output),
        (status, _) => Err(format!("{program} failed with {status}")),
    }
}
