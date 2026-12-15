use super::{Paths, System, World, config, history_snapshot, hooks, registry};
use super::{absolute, report::report};
use registry::encode;
use std::ffi::OsString;

pub fn whereis(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let [arg] = args else {
        return Err("usage: janise whereis PATH".into());
    };
    let path = absolute(arg)?;
    let config = config::load(&paths.config_file())?;
    let world = System {
        janise: std::env::current_exe().map_err(|e| e.to_string())?,
    };
    let mounts = world.mounts(&config.root);
    let events = history_snapshot(&paths.registry(), &mounts)?;
    if std::fs::symlink_metadata(&path).is_ok() && !hooks::only_notice(&path) {
        println!("Present at {}", encode(&path));
    }
    let mut found = false;
    for event in events
        .iter()
        .rev()
        .filter(|e| path.starts_with(&e.original))
    {
        found = true;
        report(event, &path);
    }
    if !found {
        println!("No retained deletion history for {}", encode(&path));
    }
    Ok(())
}
