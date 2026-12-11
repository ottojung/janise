use super::{Candidate, Item, nearest};
use std::collections::HashSet;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};

pub struct Scope<'a> {
    pub device: u64,
    pub bin: &'a Path,
    pub items: &'a [Item],
    pub skip: &'a HashSet<PathBuf>,
}

pub fn explore(scope: &Scope, directory: &Path, found: &mut Vec<Candidate>) {
    let entries = match std::fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(e) => return eprintln!("janise: cannot list {}: {e}", directory.display()),
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if path == scope.bin || meta.dev() != scope.device {
            continue;
        }
        let inside = |p: &Path| p.starts_with(&path) && p != path;
        if meta.is_dir() && (inside(scope.bin) || scope.items.iter().any(|i| inside(&i.path))) {
            explore(scope, &path, found);
        } else if !scope.skip.contains(&path) {
            let registration = nearest::nearest(scope.items, &path);
            found.push(Candidate {
                path,
                directory: meta.is_dir(),
                registration,
            });
        }
    }
}
