mod measure;

use super::{Raw, valuation};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Janise's measurements and valuation runs, replaceable in tests.
pub trait World {
    /// Available bytes on the filesystem containing root.
    fn available(&self, root: &Path) -> std::io::Result<u64>;
    /// Access time in nanoseconds; unreadable times sort as newest.
    fn atime(&self, path: &Path) -> i128;
    fn size(&self, path: &Path) -> u64;
    fn valuate(&self, module: &Path, path: &Path, root: &Path, limit: u64) -> Raw;
}

/// The real system. `janise` is the executable that runs valuation children.
pub struct System {
    pub janise: PathBuf,
    pub backstop: Duration,
}

impl World for System {
    fn available(&self, root: &Path) -> std::io::Result<u64> {
        measure::available(root)
    }
    fn atime(&self, path: &Path) -> i128 {
        let nanos =
            |m: std::fs::Metadata| m.atime() as i128 * 1_000_000_000 + m.atime_nsec() as i128;
        std::fs::symlink_metadata(path).map_or(i128::MAX, nanos)
    }
    fn size(&self, path: &Path) -> u64 {
        measure::size(path)
    }
    fn valuate(&self, module: &Path, path: &Path, root: &Path, limit: u64) -> Raw {
        valuation::run(&self.janise, module, path, root, limit, self.backstop)
    }
}
