use super::Entry;
use super::{Candidate, Ctx, Item};
use std::{cell::RefCell, collections::HashSet, path::PathBuf};

#[derive(Default)]
pub struct Interactive {
    skipped: RefCell<HashSet<PathBuf>>,
}

impl Ctx<'_> {
    pub fn skip_bin(&mut self, entry: &Entry) {
        if let (Some(interactive), Some(path)) = (self.interactive, &entry.receipt.registration) {
            interactive.skipped.borrow_mut().insert(path.clone());
        } else {
            self.skip.insert(entry.payload.clone());
        }
    }

    pub fn bin_skipped(&self, entry: &Entry) -> bool {
        self.interactive
            .zip(entry.receipt.registration.as_ref())
            .is_some_and(|(interactive, path)| interactive.skipped.borrow().contains(path))
    }
}

impl Interactive {
    pub fn skip(&self, item: &Item) {
        self.skipped.borrow_mut().insert(item.path.clone());
    }
}
pub fn retain(interactive: Option<&Interactive>, candidates: &mut Vec<Candidate>, items: &[Item]) {
    if let Some(interactive) = interactive {
        let skipped = interactive.skipped.borrow();
        candidates.retain(|c| {
            c.registration
                .is_none_or(|i| !skipped.contains(&items[i].path))
        });
    }
}
