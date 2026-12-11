use super::{Paths, System, config, dry_run, registry, wake_up};
use std::time::Duration;

/// Wake at the configured interval until stopped. Configuration and
/// registry are reloaded at each wake-up.
pub fn run(paths: &Paths) -> Result<(), String> {
    let lock = registry::try_exclusive(&paths.daemon_lock())?;
    let _lock = lock.ok_or("another janise daemon is running for this registry")?;
    let world = system()?;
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

/// One dry-run wake-up, then exit. It takes no daemon lock, so it can run
/// beside the daemon.
pub fn dry(paths: &Paths) -> Result<(), String> {
    let config = config::load(&paths.config_file())?;
    dry_run(&system()?, &config, paths);
    Ok(())
}

fn system() -> Result<System, String> {
    let janise = std::env::current_exe().map_err(|e| format!("cannot locate janise: {e}"))?;
    Ok(System { janise })
}
