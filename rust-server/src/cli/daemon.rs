use super::{Paths, System, config, dry_run, registry, wake_up};
use std::ffi::OsString;

/// Run one wake-up unless daemon mode is selected. Dry previews take no lock.
pub fn run(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let (mut daemon, mut dry) = (false, false);
    for arg in args {
        if arg == "--daemon" && !daemon {
            daemon = true;
        } else if arg == "--dry" && !dry {
            dry = true;
        } else {
            return Err(format!(
                "unknown or repeated run option: {}",
                arg.to_string_lossy()
            ));
        }
    }
    let _lock = if dry {
        None
    } else {
        Some(
            registry::try_exclusive(&paths.daemon_lock())?
                .ok_or("another janise daemon is running for this registry")?,
        )
    };
    let world = system()?;
    let mut interval = None;
    loop {
        match config::load(&paths.config_file()) {
            Ok(config) => {
                interval = Some(config.wake_up_interval);
                if dry {
                    dry_run(&world, &config, paths);
                } else {
                    wake_up(&world, &config, paths);
                }
            }
            Err(e) if interval.is_some() => eprintln!("janise: {e}; skipping this wake-up"),
            Err(e) => return Err(e),
        }
        if !daemon {
            return Ok(());
        }
        std::thread::sleep(interval.unwrap_or_default());
    }
}

fn system() -> Result<System, String> {
    let janise = std::env::current_exe().map_err(|e| format!("cannot locate janise: {e}"))?;
    Ok(System { janise })
}
