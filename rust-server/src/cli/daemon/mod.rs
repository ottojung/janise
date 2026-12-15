mod flags;
mod system;
mod wait;
use system::system;

use super::{Mode, Paths, RunOptions, System, World, config, registry, run_wake};
use std::ffi::OsString;

/// Run one wake-up unless daemon mode is selected. Dry previews take no lock.
pub fn run(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let (daemon, options) = flags::parse(args)?;
    let _lock = if options.dry {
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
                if options.agent == Some(true) && config.agent_script.is_none() {
                    return Err("--with-agent requires a configured agent_script".into());
                }
                run_wake(&world, &config, paths, options);
                if daemon && !options.dry && !options.interactive && options.mode == Mode::Auto {
                    wait::pressure(&world, &config);
                    continue;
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
