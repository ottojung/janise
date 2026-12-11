use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// A dry run of one wake-up: Janise reports what it would do instead of
/// doing it, and counts what it would delete as freed.
#[derive(Default)]
pub struct Dry {
    freed: Cell<u64>,
    said: RefCell<HashSet<String>>,
    expired: RefCell<HashSet<PathBuf>>,
    removed: RefCell<HashSet<PathBuf>>,
}

impl Dry {
    /// Report an action Janise would take, once per dry run.
    pub fn would(&self, action: String) {
        if self.said.borrow_mut().insert(action.clone()) {
            println!("janise: would {action}");
        }
    }

    /// A reported retention removal excludes this store from later discovery.
    pub fn expire(&self, store: &Path) {
        self.expired.borrow_mut().insert(store.to_path_buf());
    }

    pub fn expired(&self, store: &Path) -> bool {
        self.expired.borrow().contains(store)
    }

    /// A failed module would be gone for the rest of this wake-up.
    pub fn remove_module(&self, module: &Path) {
        self.removed.borrow_mut().insert(module.to_path_buf());
    }

    pub fn removed_module(&self, module: &Path) -> bool {
        self.removed.borrow().contains(module)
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
