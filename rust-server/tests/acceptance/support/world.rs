use super::usage::used;
use super::{Env, JANISE};
use janise::collect::{System, World};
use janise::config::Config;
use janise::valuation::Raw;
use std::cell::Cell;
use std::path::{Path, PathBuf};

/// The real system, except that available space is a fixed capacity minus
/// the bytes of the files under the root. Counts expensive measurements.
pub struct Fake {
    system: System,
    capacity: u64,
    root: PathBuf,
    pub valuations: Cell<usize>,
    pub atimes: Cell<usize>,
    pub sizes: Cell<usize>,
}

impl Fake {
    pub fn new(env: &Env, capacity: u64) -> Fake {
        let janise = PathBuf::from(JANISE);
        Fake {
            system: System { janise },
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

impl World for Fake {
    fn available(&self, _: &Path) -> std::io::Result<u64> {
        Ok(self.capacity.saturating_sub(used(&self.root)))
    }
    fn atime(&self, path: &Path) -> i128 {
        self.atimes.set(self.atimes.get() + 1);
        self.system.atime(path)
    }
    fn size(&self, path: &Path) -> u64 {
        self.sizes.set(self.sizes.get() + 1);
        self.system.size(path)
    }
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        self.valuations.set(self.valuations.get() + 1);
        self.system.valuate(module, path, config)
    }
}
