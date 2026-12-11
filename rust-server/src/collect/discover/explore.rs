use super::visit::visit;
use super::{Candidate, Item, Mount};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub struct Scope<'a> {
    pub mounts: &'a HashMap<&'a Path, &'a Mount>,
    pub bins: &'a HashSet<PathBuf>,
    pub items: &'a [Item],
    pub skip: &'a HashSet<PathBuf>,
}

pub fn explore(scope: &Scope, directory: &Path, mount: &Path, found: &mut Vec<Candidate>) {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) => return eprintln!("janise: cannot list {}: {e}", directory.display()),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if scope.bins.contains(&path) {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        if !scope.mounts.contains_key(path.as_path()) {
            visit(scope, &path, &meta, mount, found);
        }
    }
}
