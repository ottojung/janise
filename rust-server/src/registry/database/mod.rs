mod lock;
pub use lock::{Lock, try_exclusive};
use rusqlite::{Connection, OpenFlags, TransactionBehavior};
use std::path::Path;
use std::time::Duration;

/// Open the existing database.
pub fn open(path: &Path) -> Result<Connection, String> {
    connect(path, OpenFlags::SQLITE_OPEN_READ_WRITE)
}

/// Open the existing database without allowing writes or recovery.
pub fn open_read_only(path: &Path) -> Result<Connection, String> {
    connect(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
}

/// Run `work` in a transaction that excludes every other writer, waiting
/// for them first. The transaction commits only if `work` succeeds.
pub fn exclusively<T>(
    path: &Path,
    work: impl FnOnce(&Connection) -> Result<T, String>,
) -> Result<T, String> {
    exclusively_on(&mut open(path)?, work).map_err(|e| format!("registry {}: {e}", path.display()))
}

pub fn exclusively_on<T>(
    connection: &mut Connection,
    work: impl FnOnce(&Connection) -> Result<T, String>,
) -> Result<T, String> {
    let transaction = connection
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|e| e.to_string())?;
    let result = work(&transaction)?;
    transaction.commit().map_err(|e| e.to_string())?;
    Ok(result)
}

pub fn connect(path: &Path, flags: OpenFlags) -> Result<Connection, String> {
    let connection = Connection::open_with_flags(path, flags)
        .map_err(|e| format!("cannot open {}: {e}", path.display()))?;
    connection
        .busy_timeout(Duration::from_millis(i32::MAX as u64))
        .map_err(|e| e.to_string())?;
    Ok(connection)
}
