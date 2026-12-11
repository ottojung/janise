mod agent;
mod create;
mod date;
mod notice;
mod notice_file;
mod run;
mod wait;
mod warn;

use super::config::Config;
use super::registry::decode;
pub use agent::{Answer, Choice, consult};
pub use create::create_once;
pub use date::utc;
pub use notice::{global, notify};
pub use notice_file::{NOTICE_FILE, only_notice};
pub use run::{Invocation, run};
pub use warn::{WARNING_PREFIX, warn};

/// Run and require a successful exit, returning captured stdout.
pub fn run_ok(call: Invocation) -> Result<Vec<u8>, String> {
    let program = call.program.display().to_string();
    match run(call)? {
        (status, output) if status.success() => Ok(output),
        (status, _) => Err(format!("{program} failed with {status}")),
    }
}
