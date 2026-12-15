use super::database::{connect, exclusively_on};
use rusqlite::OpenFlags;
use std::path::Path;

const SCHEMA: &str = "CREATE TABLE registration (
    path BLOB PRIMARY KEY NOT NULL,
    store BLOB NOT NULL,
    notification_script INTEGER NOT NULL,
    idle_since INTEGER,
    observed TEXT
);
CREATE TABLE bin (
    path BLOB PRIMARY KEY NOT NULL,
    device INTEGER,
    inode INTEGER
);
CREATE TABLE deletion (
    payload BLOB PRIMARY KEY NOT NULL,
    original BLOB NOT NULL,
    staged_at INTEGER NOT NULL,
    ended_at INTEGER,
    purged INTEGER NOT NULL,
    blocked INTEGER NOT NULL
)";

/// Create the database with an empty registry. Returns false if it exists.
pub fn create(path: &Path) -> Result<bool, String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE;
    let mut connection = connect(path, flags)?;
    let created = exclusively_on(&mut connection, |database| {
        let tables: i64 = database
            .query_row("SELECT count(*) FROM sqlite_schema", [], |row| row.get(0))
            .map_err(|e| e.to_string())?;
        let missing = tables == 0;
        if missing {
            database.execute_batch(SCHEMA).map_err(|e| e.to_string())?;
        }
        Ok(missing)
    });
    created.map_err(|e| format!("cannot create {}: {e}", path.display()))
}
