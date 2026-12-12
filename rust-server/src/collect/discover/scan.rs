use super::aliases;
use super::dedup::dedup;
use super::explore::{Scope, explore};
use super::{Candidate, Item, Mount};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// Find candidates under `root` on the mounts in `targets`, descending
/// through other mounts only where a target mount lies beneath them.
/// Recorded bin paths are never candidates and never descended into.
#[allow(clippy::too_many_arguments)]
pub fn entries(
    root: &Path,
    mounts: &[Mount],
    targets: &HashSet<PathBuf>,
    bins: &HashSet<PathBuf>,
    items: &[Item],
    skip: &HashSet<PathBuf>,
) -> Vec<Candidate> {
    let by_point: HashMap<&Path, &Mount> = mounts.iter().map(|m| (m.point.as_path(), m)).collect();
    let bins = aliases::bin_paths(bins, mounts);
    let mut found = Vec::new();
    let scope = Scope {
        mounts: &by_point,
        bins: &bins,
        items,
        skip,
    };
    let mut points: Vec<_> = targets
        .iter()
        .filter(|p| p.starts_with(root) && !bins.iter().any(|b| p.starts_with(b)))
        .collect();
    points.sort();
    for point in points {
        explore(&scope, point, point, &mut found);
    }
    dedup(found, skip, mounts)
}
