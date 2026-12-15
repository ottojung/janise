use super::{BinState, Bins, Entry, Mount, Path, World, assess, fs, lookup, mount_id};
use std::collections::HashSet;

impl Bins {
    pub fn scan_pool(&mut self, pool: u64, mounts: &[Mount], world: &dyn World) {
        let mut seen = HashSet::new();
        let blocked: HashSet<_> = self
            .history
            .iter()
            .filter(|e| e.blocked && e.ended_at.is_none())
            .map(|e| e.payload.as_path())
            .collect();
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
                    .filter_map(|dir| entry(&dir.path(), bin, pool, world))
                    .map(|mut e| {
                        e.blocked = blocked.contains(e.payload.as_path());
                        e
                    }),
            );
        }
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
