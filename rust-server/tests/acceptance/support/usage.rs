use std::path::Path;

/// Bytes of the files under `path`, ignoring directory sizes.
pub fn used(path: &Path) -> u64 {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => std::fs::read_dir(path)
            .unwrap()
            .flatten()
            .filter(|e| e.file_name() != "receipt.json")
            .map(|e| used(&e.path()))
            .sum(),
        Ok(meta) => meta.len(),
        Err(_) => 0,
    }
}

use super::{Env, Fake, JANISE};
use janise::collect::System;
use std::cell::Cell;
use std::path::PathBuf;

impl Fake {
    pub fn new(env: &Env, capacity: u64) -> Fake {
        Fake {
            system: System {
                janise: PathBuf::from(JANISE),
            },
            capacity,
            root: env.root.clone(),
            valuations: Cell::new(0),
            atimes: Cell::new(0),
            sizes: Cell::new(0),
        }
    }

    /// Valuations run, access times read and sizes measured so far.
    pub fn counts(&self) -> [usize; 3] {
        [&self.valuations, &self.atimes, &self.sizes].map(Cell::get)
    }
}
