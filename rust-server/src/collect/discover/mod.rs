mod aliases;
mod dedup;
mod explore;
mod nearest;
mod registered;
mod scan;
mod visit;

use super::{Item, Mount, progress};
pub(super) use aliases::coordinate;
pub use scan::entries;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// A structurally disjoint deletion region on one mount.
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

/// Visit a registered mount at its root before considering independent
/// registrations beneath it. Raw entries are not competing root proposals.
#[allow(clippy::too_many_arguments)]
pub fn discover(
    root: &Path,
    mounts: &[Mount],
    targets: &HashSet<PathBuf>,
    bins: &HashSet<PathBuf>,
    items: &[Item],
    skip: &HashSet<PathBuf>,
) -> Vec<Candidate> {
    let _progress = progress("discovering candidates under", root);
    let anchors = registered::anchors(root, mounts, targets, bins, items);
    let (walk, child_skip) = registered::children(targets, skip, items, &anchors);
    let children = entries(root, mounts, &walk, bins, items, &child_skip);
    registered::frontier(anchors, children, items, skip)
}
