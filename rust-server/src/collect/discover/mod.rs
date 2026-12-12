mod aliases;
mod dedup;
mod explore;
mod nearest;
mod visit;

use super::{Item, Mount};
use dedup::dedup;
use explore::{Scope, explore};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// A maximal subtree that contains no more specific registration, no
/// mount beneath it and no bin beneath it.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub path: PathBuf,
    pub directory: bool,
    pub proposed: bool,
    /// The nearest registration governing this candidate.
    pub registration: Option<usize>,
    /// The mount containing the candidate: its bin and rename boundary.
    pub mount: PathBuf,
    /// The filesystem pool whose budget this candidate's space counts to.
    pub pool: u64,
}

/// Find candidates under `root` on the mounts in `targets`, descending
/// through other mounts only where a target mount lies beneath them.
/// Recorded bin paths are never candidates and never descended into.
#[allow(clippy::too_many_arguments)]
pub fn discover(
    root: &Path,
    mounts: &[Mount],
    targets: &HashSet<PathBuf>,
    bins: &HashSet<PathBuf>,
    items: &[Item],
    skip: &HashSet<PathBuf>,
) -> Vec<Candidate> {
    let _progress = super::progress("discovering candidates under", root);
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
