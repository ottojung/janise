use super::read::{bytes, find};
use super::{Item, exclusively};
use rusqlite::params;
use std::path::Path;

/// Record an item, returning the registration of the same path it replaced.
/// A fresh registration has no retention clock.
pub fn replace(registry: &Path, item: &Item) -> Result<Option<Item>, String> {
    exclusively(registry, |database| {
        let replaced = find(database, &item.path)?;
        database
            .execute(
                "INSERT OR REPLACE INTO registration VALUES (?1, ?2, ?3, ?4, ?5, NULL, NULL)",
                params![
                    bytes(&item.path),
                    bytes(&item.store),
                    item.notification_script,
                    item.warning_script,
                    item.metadata,
                ],
            )
            .map_err(|e| e.to_string())?;
        Ok(replaced)
    })
}

/// Remove the registration of `path`, returning it.
pub fn remove(registry: &Path, path: &Path) -> Result<Option<Item>, String> {
    exclusively(registry, |database| {
        let removed = find(database, path)?;
        let sql = "DELETE FROM registration WHERE path = ?1";
        database
            .execute(sql, [bytes(path)])
            .map_err(|e| e.to_string())?;
        Ok(removed)
    })
}
