mod assess;
mod create;
mod identify;
mod place;
mod recover;
mod remove;
mod rename;
mod sibling;
mod staged;

use super::delete::Attempt;
use super::hooks::NOTICE_FILE;
use super::registry;
pub use super::session::{Dry, Session};
use super::{Candidate, Config, Item, Mount, Valuation, World, discover_entries, valuation};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub use assess::mount_id;
pub use place::initialize;
pub use recover::recover;
pub use rename::{Transfer, mount_children, transfer};
use staged::move_with_receipt;
pub use staged::{Entry, Receipt, lookup, purge};

/// The bin immediately beneath a mount root is `.janise-bin`; numbered
/// variants follow when that name is taken by something Janise does not own.
pub const PREFIX: &str = ".janise-bin";

/// The bins of one wake-up: every recorded bin path, the bin serving each
/// mount, and fallback bins serving a parent directory.
#[derive(Default)]
pub struct Bins {
    pub staged: Vec<Entry>,
    pub recorded: HashMap<PathBuf, Option<(u64, u64)>>,
    pub mounts: HashMap<PathBuf, PathBuf>,
    pub parents: HashMap<PathBuf, PathBuf>,
}

impl Bins {
    /// Load the recorded bins without changing anything.
    pub fn load(registry_path: &Path) -> Result<Bins, String> {
        let database = registry::open_read_only(registry_path)?;
        let mut state = Bins::default();
        for bin in registry::bins(&database)? {
            state.recorded.insert(bin.path, bin.identity);
        }
        Ok(state)
    }

    /// Every bin path discovery must leave alone.
    pub fn paths(&self) -> HashSet<PathBuf> {
        let mut paths: HashSet<PathBuf> = self.recorded.keys().cloned().collect();
        paths.extend(self.mounts.values().cloned());
        paths.extend(self.parents.values().cloned());
        paths
    }
}

/// Stop this wake-up's collection after a registry failure.
pub fn abort(error: &str) -> Attempt {
    eprintln!("janise: {error}; stopping collection until the next wake-up");
    Attempt::Abort
}
