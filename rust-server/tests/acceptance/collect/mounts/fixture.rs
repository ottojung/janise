use super::{Env, Fake, Topology};
use janise::collect::Mount;
use std::path::Path;

impl Topology {
    pub fn new(env: &Env, entries: &[(&str, u64, bool, u64)]) -> Self {
        let mounts = entries
            .iter()
            .map(|(path, pool, read_only, _)| Mount {
                point: env.at(path),
                source: env.at(path),
                pool: *pool,
                read_only: *read_only,
            })
            .collect();
        let capacities = entries
            .iter()
            .map(|(_, pool, _, bytes)| (*pool, *bytes))
            .collect();
        Self {
            fake: Fake::new(env, 0),
            mounts,
            capacities,
        }
    }
    pub(super) fn used(&self, path: &Path) -> u64 {
        match std::fs::symlink_metadata(path) {
            Ok(m) if m.is_dir() => std::fs::read_dir(path)
                .unwrap()
                .flatten()
                .filter(|e| {
                    e.file_name() != "receipt.json"
                        && !self.mounts.iter().any(|m| m.point == e.path())
                })
                .map(|e| self.used(&e.path()))
                .sum(),
            Ok(m) => m.len(),
            Err(_) => 0,
        }
    }
}
