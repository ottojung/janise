use super::Mount;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

pub fn coordinate(path: &Path, mounts: &[Mount]) -> Option<(u64, PathBuf)> {
    let mount = mounts
        .iter()
        .filter(|m| path.starts_with(&m.point))
        .max_by_key(|m| m.point.components().count())?;
    let relative = path.strip_prefix(&mount.point).ok()?;
    Some((mount.pool, mount.source.join(relative)))
}

/// Include every reachable alias of a recorded bin in discovery exclusions.
pub fn bin_paths(bins: &HashSet<PathBuf>, mounts: &[Mount]) -> HashSet<PathBuf> {
    let mut paths = bins.clone();
    for bin in bins {
        if let Some((pool, source)) = coordinate(bin, mounts) {
            for mount in mounts.iter().filter(|m| m.pool == pool) {
                if let Ok(relative) = source.strip_prefix(&mount.source) {
                    let alias = mount.point.join(relative);
                    if coordinate(&alias, mounts) == Some((pool, source.clone())) {
                        paths.insert(alias);
                    }
                }
            }
        }
    }
    paths
}

/// When mounted views overlap, partition their entries before selecting any region.
pub fn overlapping(mount: &Mount, mounts: &[Mount], targets: &HashSet<PathBuf>) -> bool {
    mounts.iter().any(|m| {
        m.pool == mount.pool
            && m.point != mount.point
            && targets.contains(&m.point)
            && (m.source.starts_with(&mount.source) || mount.source.starts_with(&m.source))
    })
}
