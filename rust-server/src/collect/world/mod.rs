mod measure;

use super::{Config, Dry, Raw, valuation};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

/// Janise's measurements and valuation runs, replaceable in tests.
pub trait World {
    /// Available bytes on the filesystem containing root.
    fn available(&self, root: &Path) -> std::io::Result<u64>;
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
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        valuation::run(&self.janise, module, path, config)
    }
}

/// Available bytes, plus what a dry run's reported deletions would free.
pub fn measure(world: &dyn World, config: &Config, dry: Option<&Dry>) -> Option<u64> {
    let available = world.available(&config.root);
    let available = available.map(|a| a.saturating_add(dry.map_or(0, Dry::freed)));
    available
        .map_err(|e| eprintln!("janise: cannot measure {}: {e}", config.root.display()))
        .ok()
}
