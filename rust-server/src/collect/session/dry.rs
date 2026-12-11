use std::cell::{Cell, RefCell};
use std::collections::HashSet;

/// A dry run of one wake-up: Janise reports what it would do instead of
/// doing it, and counts what it would delete as freed.
#[derive(Default)]
pub struct Dry {
    freed: Cell<u64>,
    said: RefCell<HashSet<String>>,
}

impl Dry {
    /// Report an action Janise would take, once per dry run.
    pub fn would(&self, action: String) {
        if self.said.borrow_mut().insert(action.clone()) {
            println!("janise: would {action}");
        }
    }

    /// Count the apparent size of an item the dry run would delete.
    pub fn free(&self, bytes: u64) {
        self.freed.set(self.freed.get().saturating_add(bytes));
    }

    /// Bytes the reported deletions would free.
    pub fn freed(&self) -> u64 {
        self.freed.get()
    }
}
