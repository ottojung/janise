pub mod history;
use super::read::{bytes, path};
use super::retention::now;
use super::{Bin, exclusively};
use rusqlite::{Connection, Row, params};
use std::path::Path;

/// Every recorded bin, ordered by path.
pub fn read_bins(database: &Connection) -> Result<Vec<Bin>, String> {
    let sql = "SELECT path, device, inode FROM bin ORDER BY path";
    let mut statement = database.prepare(sql).map_err(|e| e.to_string())?;
    let rows = statement.query_map([], bin).map_err(|e| e.to_string())?;
    rows.collect::<Result<_, _>>().map_err(|e| e.to_string())
}

fn bin(row: &Row) -> rusqlite::Result<Bin> {
    let device: Option<i64> = row.get(1)?;
    let inode: Option<i64> = row.get(2)?;
    let identity = device.zip(inode).map(|(d, i)| (d as u64, i as u64));
    Ok(Bin {
        path: path(row.get(0)?),
        identity,
    })
}

/// Commit a new bin's record before its directory is created.
pub fn record_bin(registry: &Path, path: &Path) -> Result<(), String> {
    let sql = "INSERT INTO bin VALUES (?1, NULL, NULL)";
    exclusively(registry, |db| {
        db.execute(sql, [bytes(path)])
            .map(drop)
            .map_err(|e| e.to_string())
    })
}

/// Record the identity of a bin directory that was just created.
pub fn identify_bin(registry: &Path, path: &Path, identity: (u64, u64)) -> Result<(), String> {
    let sql = "UPDATE bin SET device = ?1, inode = ?2 WHERE path = ?3";
    let values = params![identity.0 as i64, identity.1 as i64, bytes(path)];
    exclusively(registry, |db| {
        db.execute(sql, values).map(drop).map_err(|e| e.to_string())
    })
}

/// Delete a bin's record, once the bin is confirmed absent.
pub fn forget_bin(registry: &Path, path: &Path) -> Result<(), String> {
    exclusively(registry, |db| {
        let sql = "DELETE FROM bin WHERE path = ?1";
        db.execute(sql, [bytes(path)])
            .map(drop)
            .map_err(|e| e.to_string())
    })
}
