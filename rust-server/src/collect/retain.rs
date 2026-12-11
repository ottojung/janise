use super::{Config, Paths, encode, hooks, registry};
use registry::retention;
use std::path::Path;

/// Restart the retention clock of each registration whose deleted path
/// shows activity, then remove the registrations, with their stores, whose
/// path stayed idle for the retention period.
pub fn retain(config: &Config, paths: &Paths) {
    let now = retention::now();
    let period = config.deleted_path_retention.as_secs() as i64;
    let expired = registry::exclusively(&paths.registry(), |database| {
        for (path, recorded, _) in retention::running(database)? {
            let state = idle_state(&path);
            let active = state.is_none() || recorded.is_some_and(|r| Some(r.as_str()) != state);
            retention::record(database, &path, state, active.then_some(now))?;
        }
        retention::expire(database, now.saturating_sub(period))
    });
    let expired = expired.unwrap_or_else(|e| {
        eprintln!("janise: {e}; skipping retention");
        Vec::new()
    });
    for item in expired {
        let path = encode(&item.path);
        println!("janise: removed the registration of {path}: its path was deleted and idle");
        if let Err(e) = registry::store::remove(&item.store) {
            eprintln!("janise: {e}");
        }
    }
}

/// How a deleted path looks while idle: missing, or a directory holding
/// only its deletion notice. Anything else is activity.
fn idle_state(path: &Path) -> Option<&'static str> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some("missing"),
        Ok(meta) if meta.is_dir() && hooks::only_notice(path) => Some("notice"),
        _ => None,
    }
}
