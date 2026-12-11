use super::{Item, open};
use rusqlite::{Connection, Params, Row};
use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

const COLUMNS: &str = "path, store, notification_script, warning_script, metadata";

/// Every registration, ordered by path.
pub fn read(database: &Connection) -> Result<Vec<Item>, String> {
    select(database, "TRUE", [])
}

/// The registrations meeting an SQL condition, ordered by path.
pub fn select(
    database: &Connection,
    filter: &str,
    values: impl Params,
) -> Result<Vec<Item>, String> {
    let query = format!("SELECT {COLUMNS} FROM registration WHERE {filter} ORDER BY path");
    let mut statement = database.prepare(&query).map_err(|e| e.to_string())?;
    let rows = statement
        .query_map(values, item)
        .map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

/// The registration of exactly `path`, if any.
pub fn find(database: &Connection, path: &Path) -> Result<Option<Item>, String> {
    Ok(select(database, "path = ?1", [bytes(path)])?.pop())
}

/// Open the database at `path` and read every registration.
pub fn load(path: &Path) -> Result<Vec<Item>, String> {
    let read = open(path).and_then(|database| read(&database));
    read.map_err(|e| format!("cannot read registry {}: {e}", path.display()))
}

pub fn bytes(path: &Path) -> &[u8] {
    path.as_os_str().as_bytes()
}

pub fn path(bytes: Vec<u8>) -> PathBuf {
    PathBuf::from(OsString::from_vec(bytes))
}

fn item(row: &Row) -> rusqlite::Result<Item> {
    Ok(Item {
        path: path(row.get(0)?),
        store: path(row.get(1)?),
        notification_script: row.get(2)?,
        warning_script: row.get(3)?,
        metadata: row.get(4)?,
    })
}
