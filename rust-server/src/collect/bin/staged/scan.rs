use super::{BinState, Bins, Entry, Mount, Path, World, assess, fs, lookup, mount_id};
use std::collections::HashSet;

impl Bins {
    pub fn scan_pool(&mut self, pool: u64, mounts: &[Mount], world: &dyn World) {
        let mut seen = HashSet::new();
        for (bin, id) in &self.recorded {
            let mount = mounts
                .iter()
                .filter(|m| bin.starts_with(&m.point))
                .max_by_key(|m| m.point.components().count());
            if !mount.is_some_and(|m| m.pool == pool && !m.read_only)
                || !matches!(assess(bin, *id, mounts), BinState::Owned)
                || !seen.insert(*id)
            {
                continue;
            }
            let Ok(dirs) = fs::read_dir(bin) else {
                continue;
            };
            self.staged.extend(
                dirs.flatten()
                    .filter_map(|dir| entry(&dir.path(), bin, pool, world)),
            );
        }
    }

    pub fn staged_bytes(&self, pool: u64) -> u64 {
        self.staged
            .iter()
            .filter(|entry| entry.pool == pool)
            .map(|e| e.bytes)
            .fold(0, u64::saturating_add)
    }
}

fn entry(dir: &Path, bin: &Path, pool: u64, world: &dyn World) -> Option<Entry> {
    let payload = dir.join("item");
    let identity = mount_id(bin).ok()?;
    if !fs::symlink_metadata(dir).ok()?.is_dir()
        || mount_id(dir).ok()? != identity
        || mount_id(&payload).ok()? != identity
    {
        return None;
    }
    lookup(&payload, pool, world)
}
