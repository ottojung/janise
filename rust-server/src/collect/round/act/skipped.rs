use super::{Candidate, Item};
use std::{cell::RefCell, collections::HashSet, path::PathBuf};

#[derive(Default)]
pub struct Interactive {
    skipped: RefCell<HashSet<PathBuf>>,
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
