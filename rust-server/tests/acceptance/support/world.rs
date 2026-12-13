use super::usage::used;
use janise::collect::{Mount, System, World};
use janise::config::Config;
use janise::valuation::Raw;
use std::cell::Cell;
use std::path::{Path, PathBuf};

/// The real system, except that available space is a fixed capacity minus
/// the bytes of the files under the root. Counts expensive measurements.
pub struct Fake {
    pub(super) system: System,
    pub(super) capacity: u64,
    pub(super) root: PathBuf,
    pub valuations: Cell<usize>,
    pub atimes: Cell<usize>,
    pub sizes: Cell<usize>,
}

impl World for Fake {
    fn available(&self, _: &Path) -> std::io::Result<u64> {
        Ok(self.capacity.saturating_sub(used(&self.root)))
    }
    fn mounts(&self, _: &Path) -> Vec<Mount> {
        vec![Mount {
            point: self.root.clone(),
            source: self.root.clone(),
            pool: 1,
            read_only: false,
        }]
    }
    fn atime(&self, path: &Path) -> i128 {
        self.atimes.set(self.atimes.get() + 1);
        self.system.atime(path)
    }
    fn size(&self, path: &Path) -> u64 {
        self.sizes.set(self.sizes.get() + 1);
        self.system.size(path)
    }
    fn bin_bytes(&self, path: &Path) -> u64 {
        used(path)
    }
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        self.valuations.set(self.valuations.get() + 1);
        self.system.valuate(module, path, config)
    }
}
