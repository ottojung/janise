use super::Fake;
use janise::collect::{Mount, World};
use janise::config::Config;
use janise::valuation::Raw;
use std::path::Path;

pub struct Topology {
    pub fake: Fake,
    pub(super) mounts: Vec<Mount>,
    pub(super) capacities: Vec<(u64, u64)>,
}

impl World for Topology {
    fn available(&self, path: &Path) -> std::io::Result<u64> {
        let pool = self.mounts.iter().find(|m| m.point == path).unwrap().pool;
        let capacity = self
            .capacities
            .iter()
            .find(|(id, _)| *id == pool)
            .unwrap()
            .1;
        let used: u64 = self
            .mounts
            .iter()
            .filter(|m| m.pool == pool)
            .map(|m| self.used(&m.point))
            .sum();
        Ok(capacity.saturating_sub(used))
    }
    fn mounts(&self, _: &Path) -> Vec<Mount> {
        self.mounts.clone()
    }
    fn atime(&self, path: &Path) -> i128 {
        self.fake.atime(path)
    }
    fn size(&self, path: &Path) -> u64 {
        self.fake.size(path)
    }
    fn bin_bytes(&self, path: &Path) -> u64 {
        self.used(path)
    }
    fn valuate(&self, module: &Path, path: &Path, config: &Config) -> Raw {
        self.fake.valuate(module, path, config)
    }
}
