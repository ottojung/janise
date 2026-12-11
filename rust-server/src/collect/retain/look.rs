use super::{Item, hooks, registry};
use registry::retention;
use rusqlite::Connection;
use std::path::Path;

const ACTIVE: &str = "active";

/// What a wake-up sees at a deleted path, and the new start of its clock
/// when it is active or its idle form changed.
pub fn look(path: &Path, previous: Option<&str>, now: i64) -> (&'static str, Option<i64>) {
    let seen = observe(path);
    let restart = seen == ACTIVE || previous.is_some_and(|p| p != seen);
    (seen, restart.then_some(now))
}

/// The registrations a wake-up would remove, without recording anything.
pub fn expiring(database: &Connection, now: i64, limit: i64) -> Result<Vec<Item>, String> {
    let mut idle = Vec::new();
    for (path, previous, since) in retention::running(database)? {
        let (_, restart) = look(&path, previous.as_deref(), now);
        if restart.is_none() && since < limit {
            idle.push(path);
        }
    }
    let items = registry::read(database)?;
    Ok(items
        .into_iter()
        .filter(|i| idle.contains(&i.path))
        .collect())
}

/// How a deleted path looks: idle when missing or a directory holding only
/// its deletion notice, and active otherwise.
fn observe(path: &Path) -> &'static str {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => "missing",
        Ok(meta) if meta.is_dir() && hooks::only_notice(path) => "notice",
        _ => ACTIVE,
    }
}
