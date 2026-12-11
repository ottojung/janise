use super::Item;
use std::path::Path;

/// Registrations whose path is an ancestor of, or equal to, `path`, nearest first.
pub fn chain(items: &[Item], path: &Path) -> Vec<usize> {
    let mut chain: Vec<usize> = (0..items.len())
        .filter(|&i| path.starts_with(&items[i].path))
        .collect();
    chain.sort_by_key(|&i| std::cmp::Reverse(items[i].path.components().count()));
    chain
}
