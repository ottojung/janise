mod read;
mod write;

use super::{bytes, now, path};
pub use read::read;
use rusqlite::{Connection, params};
use std::path::PathBuf;
pub use write::{record, rotate};

#[derive(Clone, Debug, PartialEq)]
pub struct Event {
    pub original: PathBuf,
    pub payload: PathBuf,
    pub staged_at: i64,
    pub ended_at: Option<i64>,
    pub purged: bool,
    pub blocked: bool,
    /// Observation, not persisted: the recorded bin and payload were verified.
    pub available: bool,
}
impl Event {
    pub fn finish(&mut self, purged: bool) {
        self.ended_at = Some(now());
        self.purged = purged;
        self.blocked = false;
        self.available = false;
    }
}
pub const RETENTION: i64 = 7 * 24 * 60 * 60;
