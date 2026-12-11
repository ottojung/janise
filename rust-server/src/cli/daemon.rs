use super::{Paths, System, config, registry, wake_up};
use std::time::Duration;

/// Wake at the configured interval until stopped. Configuration and
/// registry are reloaded at each wake-up.
pub fn run(paths: &Paths) -> Result<(), String> {
    let lock = registry::try_exclusive(&paths.daemon_lock())?;
    let _lock = lock.ok_or("another janise daemon is running for this registry")?;
    let janise = std::env::current_exe().map_err(|e| format!("cannot locate janise: {e}"))?;
    let world = System {
        janise,
        backstop: super::HOOK_TIMEOUT,
    };
    let mut interval: Option<Duration> = None;
    loop {
        match config::load(&paths.config_file()) {
            Ok(config) => {
                interval = Some(config.wake_up_interval);
                wake_up(&world, &config, paths);
            }
            Err(e) if interval.is_some() => eprintln!("janise: {e}; skipping this wake-up"),
            Err(e) => return Err(e),
        }
        std::thread::sleep(interval.unwrap_or_default());
    }
}
