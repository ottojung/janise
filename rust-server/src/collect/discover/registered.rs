mod children;
mod frontier;

use super::{Candidate, Item, Mount, aliases, nearest::nearest};
pub use children::children;
pub use frontier::frontier;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

pub fn anchors(
    root: &Path,
    mounts: &[Mount],
    targets: &HashSet<PathBuf>,
    bins: &HashSet<PathBuf>,
    items: &[Item],
) -> Vec<Candidate> {
    let bins = aliases::bin_paths(bins, mounts);
    mounts
        .iter()
        .filter(|m| {
            targets.contains(&m.point)
                && m.point.starts_with(root)
                && !bins.iter().any(|b| m.point.starts_with(b))
                && !aliases::overlapping(m, mounts, targets)
        })
        .filter_map(|mount| {
            let index = items.iter().position(|item| item.path == mount.point)?;
            Some(Candidate {
                path: mount.point.clone(),
                directory: true,
                proposed: false,
                registration: Some(index),
                mount: mount.point.clone(),
                pool: mount.pool,
            })
        })
        .collect()
}
