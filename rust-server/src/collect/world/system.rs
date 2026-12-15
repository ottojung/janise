use super::{Config, Mount, Path, PathBuf, Raw, World, allocated, measure, mounts, valuation};
use std::os::unix::fs::MetadataExt;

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
    fn estimate(&self, path: &Path, limit: u64, budget: usize) -> (u64, bool) {
        let _progress = path
            .is_dir()
            .then(|| super::progress("estimating allocated bytes for", path));
        allocated::estimate(path, limit, budget)
    }
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        valuation::run(&self.janise, module, path, config)
    }
}
