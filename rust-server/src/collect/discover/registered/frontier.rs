use super::{Candidate, HashSet, Item, PathBuf, nearest};

pub fn frontier(
    anchors: Vec<Candidate>,
    mut children: Vec<Candidate>,
    items: &[Item],
    skip: &HashSet<PathBuf>,
) -> Vec<Candidate> {
    children.retain(|c| {
        !anchors
            .iter()
            .any(|a| c.mount == a.mount && c.registration == a.registration)
    });
    anchors
        .into_iter()
        .filter(|a| {
            !skip
                .iter()
                .any(|p| p.starts_with(&a.path) && nearest(items, p) == a.registration)
        })
        .chain(children)
        .collect()
}
