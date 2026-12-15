mod blocked;
mod events;
pub use blocked::mark_blocked;
mod observe;

use super::{
    BinState, Bins, Mount, Path, PathBuf, Receipt, assess, fs, io, mount_id, registry, stage,
};
pub use events::{purge, record_stage};
use registry::history::{self, Event};
use registry::retention::now;
use std::collections::{HashMap, HashSet};

impl Bins {
    pub fn load(registry_path: &Path) -> Result<Self, String> {
        let database = registry::open_read_only(registry_path)?;
        let mut state = Self {
            history: history::read(&database)?,
            ..Default::default()
        };
        for bin in registry::bins(&database)? {
            state.recorded.insert(bin.path, bin.identity);
        }
        Ok(state)
    }

    /// Reconcile receipt-only interrupted moves and observed missing payloads.
    /// This reads bin entry metadata, never walks the payloads.
    pub fn reconcile_history(&mut self, path: &Path, mounts: &[Mount], persist: bool) {
        let changes = observe::observe(self, mounts);
        if persist
            && let Err(e) = registry::exclusively(path, |db| {
                for event in &changes {
                    history::record(db, event)?;
                }
                history::rotate(db, now())
            })
        {
            eprintln!("janise: cannot reconcile deletion history: {e}");
        }
        self.history
            .sort_by(|a, b| (a.staged_at, &a.payload).cmp(&(b.staged_at, &b.payload)));
        self.history
            .retain(|e| e.ended_at.is_none_or(|t| t >= now() - history::RETENTION));
    }
}

pub fn snapshot(path: &Path, mounts: &[Mount]) -> Result<Vec<Event>, String> {
    let mut bins = Bins::load(path)?;
    bins.reconcile_history(path, mounts, false);
    Ok(bins.history)
}
