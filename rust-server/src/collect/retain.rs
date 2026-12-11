use super::{Config, Paths, encode, hooks, registry};
use registry::retention;
use std::path::Path;

/// Restart the retention clock of each registration whose deleted path is
/// active, became idle again or changed between the two idle forms, then
/// remove the registrations, with their stores, whose path stayed idle for
/// the retention period.
pub fn retain(config: &Config, paths: &Paths) {
    let now = retention::now();
    let period = config.deleted_path_retention.as_secs() as i64;
    let expired = registry::exclusively(&paths.registry(), |database| {
        for (path, previous, _) in retention::running(database)? {
            let seen = observe(&path);
            let restart = seen == ACTIVE || previous.is_some_and(|p| p != seen);
            retention::record(database, &path, seen, restart.then_some(now))?;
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

const ACTIVE: &str = "active";

/// How a deleted path looks: idle when missing or a directory holding only
/// its deletion notice, and active otherwise.
fn observe(path: &Path) -> &'static str {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing",
        Ok(meta) if meta.is_dir() && hooks::only_notice(path) => "notice",
        _ => ACTIVE,
    }
}
