use super::{Item, Session, Valuation};
use std::path::Path;

/// Whether a mount subtree holds anything a deletion could ever take:
/// some region whose effective valuation is not infinite. An infinite
/// covering registration makes the mount protected unless a nested
/// registration inside it is itself reclaimable.
impl Session<'_> {
    pub fn reclaimable(&mut self, mount: &Path, boundaries: &[&Path]) -> bool {
        match nearest(self.items, mount) {
            None => true,
            Some(index) => self.region(index, mount, boundaries),
        }
    }

    fn region(&mut self, index: usize, within: &Path, boundaries: &[&Path]) -> bool {
        match self.outcome(index) {
            Ok(Valuation::Finite(_)) | Err(_) => true,
            Ok(Valuation::Infinite { .. }) => self.nested_reclaimable(index, within, boundaries),
        }
    }

    fn nested_reclaimable(&mut self, parent: usize, within: &Path, boundaries: &[&Path]) -> bool {
        let children: Vec<usize> = (0..self.items.len())
            .filter(|&i| {
                let path = &self.items[i].path;
                let inside = path.starts_with(within) && path != within;
                inside
                    && !boundaries
                        .iter()
                        .any(|b| *b != within && b.starts_with(within) && path.starts_with(b))
                    && strict(self.items, path) == Some(parent)
            })
            .collect();
        children
            .into_iter()
            .any(|index| self.region(index, within, boundaries))
    }
}

fn nearest(items: &[Item], path: &Path) -> Option<usize> {
    (0..items.len())
        .filter(|&i| path.starts_with(&items[i].path))
        .max_by_key(|&i| items[i].path.components().count())
}

/// The nearest registration strictly above `path`.
fn strict(items: &[Item], path: &Path) -> Option<usize> {
    (0..items.len())
        .filter(|&i| items[i].path != path && path.starts_with(&items[i].path))
        .max_by_key(|&i| items[i].path.components().count())
}
