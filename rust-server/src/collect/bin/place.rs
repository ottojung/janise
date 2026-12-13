use super::{Bins, Config, Item, Mount, Session, World};
use std::path::Path;

/// Initialize a bin for every reachable mount that holds potentially
/// reclaimable data, even when its filesystem is not under pressure.
/// Entirely infinite-protected mounts get none.
pub fn initialize(
    bins: &mut Bins,
    world: &dyn World,
    config: &Config,
    items: &[Item],
    registry_path: &Path,
    mounts: &[Mount],
) {
    for mount in mounts.iter().filter(|m| m.read_only) {
        eprintln!(
            "janise: {} is read-only; no bin there",
            mount.point.display()
        );
    }
    let recorded = bins.paths();
    let boundaries: Vec<_> = mounts.iter().map(|m| m.point.as_path()).collect();
    let reclaimable: Vec<Mount> = {
        let mut session = Session::new(world, config, items, None, &mut *bins);
        mounts
            .iter()
            .filter(|m| {
                !m.read_only
                    && !session.bins.mounts.contains_key(&m.point)
                    && !recorded.iter().any(|b| m.point.starts_with(b))
                    && session.reclaimable(&m.point, &boundaries)
            })
            .cloned()
            .collect()
    };
    for mount in &reclaimable {
        match bins.create(registry_path, &mount.point, super::PREFIX.as_bytes()) {
            Some(bin) => drop(bins.mounts.insert(mount.point.clone(), bin)),
            None => eprintln!("janise: no bin available on {}", mount.point.display()),
        }
    }
}
