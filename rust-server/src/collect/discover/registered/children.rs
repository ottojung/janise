use super::{Candidate, HashSet, Item, PathBuf};

pub fn children(
    targets: &HashSet<PathBuf>,
    skip: &HashSet<PathBuf>,
    items: &[Item],
    anchors: &[Candidate],
) -> (HashSet<PathBuf>, HashSet<PathBuf>) {
    let anchored = |path: &PathBuf| anchors.iter().any(|a| a.path == *path);
    let walk = targets
        .iter()
        .filter(|path| {
            !anchored(path)
                || items
                    .iter()
                    .any(|i| i.path.starts_with(path) && i.path != **path)
        })
        .cloned()
        .collect();
    // Skipping the mount's own region does not skip independent registrations.
    let child_skip = skip
        .iter()
        .filter(|path| !anchored(path))
        .cloned()
        .collect();
    (walk, child_skip)
}
