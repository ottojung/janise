//! The retention clock of registrations whose path Janise deleted. The
//! clock starts at the deletion and restarts on activity at the path.
//! `observed` records how the path looked at the last wake-up: `missing`,
//! `notice` or `active`, or null before the first look.

use super::Item;
use super::read::{bytes, path, select};
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};

/// Start the clock of the registration of a deleted path, if any.
pub fn start(database: &Connection, deleted: &Path, now: i64) -> Result<(), String> {
    let sql = "UPDATE registration SET idle_since = ?1, observed = NULL WHERE path = ?2";
    let values = params![now, bytes(deleted)];
    database
        .execute(sql, values)
        .map(drop)
        .map_err(|e| e.to_string())
}

/// A running clock: the path, its last observation and when it started.
pub type Clock = (PathBuf, Option<String>, i64);

/// Every running clock.
pub fn running(database: &Connection) -> Result<Vec<Clock>, String> {
    let sql = "SELECT path, observed, idle_since FROM registration
        WHERE idle_since IS NOT NULL";
    let mut statement = database.prepare(sql).map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok((path(row.get(0)?), row.get(1)?, row.get(2)?)));
    let rows = rows.map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

/// Record an observation of a path, restarting its clock at `restart`.
pub fn record(
    database: &Connection,
    path: &Path,
    observed: &str,
    restart: Option<i64>,
) -> Result<(), String> {
    let sql = "UPDATE registration SET observed = ?1,
        idle_since = coalesce(?2, idle_since) WHERE path = ?3";
    let values = params![observed, restart, bytes(path)];
    database
        .execute(sql, values)
        .map(drop)
        .map_err(|e| e.to_string())
}

/// Remove and return the registrations whose clock started before `limit`.
/// Clocks count whole seconds, so with `limit` the current second minus the
/// retention period, every removed path was idle for the whole period.
pub fn expire(database: &Connection, limit: i64) -> Result<Vec<Item>, String> {
    let expired = select(database, "idle_since < ?1", [limit])?;
    let sql = "DELETE FROM registration WHERE idle_since < ?1";
    database.execute(sql, [limit]).map_err(|e| e.to_string())?;
    Ok(expired)
}

/// The current time in whole seconds since the Unix epoch.
pub fn now() -> i64 {
    let elapsed = std::time::UNIX_EPOCH.elapsed().unwrap_or_default();
    elapsed.as_secs() as i64
}
