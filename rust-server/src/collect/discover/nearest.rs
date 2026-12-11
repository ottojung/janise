use super::Item;
use std::path::Path;

/// The nearest registration whose path is an ancestor of, or equal to, `path`.
pub fn nearest(items: &[Item], path: &Path) -> Option<usize> {
    (0..items.len())
        .filter(|&i| path.starts_with(&items[i].path))
        .max_by_key(|&i| items[i].path.components().count())
}
