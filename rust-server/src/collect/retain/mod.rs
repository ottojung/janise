mod load;
mod look;
pub use load::load;

use super::{Config, Dry, Item, Paths, encode, hooks, registry};
use registry::retention;

/// Restart the retention clock of each registration whose deleted path is
/// active, became idle again or changed between the two idle forms, then
/// remove the registrations, with their stores, whose path stayed idle for
/// the retention period. A dry run reports the removals and records nothing.
pub fn retain(config: &Config, paths: &Paths, dry: Option<&Dry>) {
    let now = retention::now();
    let limit = now.saturating_sub(config.deleted_path_retention.as_secs() as i64);
    let expired = match dry {
        Some(_) => registry::open_read_only(&paths.registry())
            .and_then(|db| look::expiring(&db, now, limit)),
        None => registry::exclusively(&paths.registry(), |database| {
            for (path, previous, _) in retention::running(database)? {
                let (seen, restart) = look::look(&path, previous.as_deref(), now);
                retention::record(database, &path, seen, restart)?;
            }
            retention::expire(database, limit)
        }),
    };
    let expired = expired.unwrap_or_else(|e| {
        eprintln!("janise: {e}; skipping retention");
        Vec::new()
    });
    for item in expired {
        remove(&item, dry);
    }
}

fn remove(item: &Item, dry: Option<&Dry>) {
    let path = encode(&item.path);
    let why = "its path was deleted and idle";
    let Some(dry) = dry else {
        println!("janise: removed the registration of {path}: {why}");
        if let Err(e) = registry::store::remove(&item.store) {
            eprintln!("janise: {e}");
        }
        return;
    };
    dry.expire(&item.store);
    dry.would(format!(
        "remove the registration of {path} and its store: {why}"
    ));
}
