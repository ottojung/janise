pub(super) mod measure;
mod mounts;
mod parse;

use super::{Config, Dry, Raw, progress, valuation};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// One mount reachable beneath the managed root. `pool` identifies the
/// shared space budget (mounts of one filesystem share it); `point` is
/// the rename boundary and the place a bin for this mount goes.
#[derive(Clone, Debug, PartialEq)]
pub struct Mount {
    pub point: PathBuf,
    /// The mount root relative to its filesystem, for bind aliases.
    pub source: PathBuf,
    pub pool: u64,
    pub read_only: bool,
}

/// Janise's measurements and valuation runs, replaceable in tests.
pub trait World {
    /// Available bytes on the filesystem containing `path`.
    fn available(&self, path: &Path) -> std::io::Result<u64>;
    /// The mounts at or beneath `root`, plus `root` itself standing for
    /// the mount that contains it.
    fn mounts(&self, root: &Path) -> Vec<Mount>;
    /// Access time in nanoseconds; unreadable times sort as newest.
    fn atime(&self, path: &Path) -> i128;
    fn size(&self, path: &Path) -> u64;
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw;
}

/// The real system. `janise` is the executable that runs valuation children.
pub struct System {
    pub janise: PathBuf,
}

impl World for System {
    fn available(&self, path: &Path) -> std::io::Result<u64> {
        measure::available(path)
    }
    fn mounts(&self, root: &Path) -> Vec<Mount> {
        mounts::mounts(root)
    }
    fn atime(&self, path: &Path) -> i128 {
        let nanos =
            |m: std::fs::Metadata| m.atime() as i128 * 1_000_000_000 + m.atime_nsec() as i128;
        std::fs::symlink_metadata(path).map_or(i128::MAX, nanos)
    }
    fn size(&self, path: &Path) -> u64 {
        measure::size(path)
    }
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        valuation::run(&self.janise, module, path, config)
    }
}

/// Available bytes on one filesystem pool, plus what a dry run's
/// reported deletions on that pool would free.
pub fn measure(world: &dyn World, pool: u64, point: &Path, dry: Option<&Dry>) -> Option<u64> {
    let freed = dry.map_or(0, |dry| dry.freed(pool));
    world
        .available(point)
        .map(|a| a.saturating_add(freed))
        .map_err(|e| eprintln!("janise: cannot measure {}: {e}", point.display()))
        .ok()
}
