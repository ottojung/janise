use super::explore::{Scope, explore};
use super::{Candidate, nearest};
use std::path::Path;

pub fn visit(
    scope: &Scope,
    path: &Path,
    meta: &std::fs::Metadata,
    mount: &Path,
    found: &mut Vec<Candidate>,
) {
    let inside = |p: &Path| p.starts_with(path) && p != path;
    let partitioned = scope.items.iter().any(|i| inside(&i.path))
        || scope.mounts.keys().any(|m| inside(m))
        || scope.bins.iter().any(|b| inside(b));
    if meta.is_dir() && partitioned {
        explore(scope, path, mount, found);
    } else if !scope.skip.contains(path) {
        found.push(Candidate {
            path: path.to_path_buf(),
            directory: meta.is_dir(),
            proposed: false,
            registration: nearest::nearest(scope.items, path),
            mount: mount.to_path_buf(),
            pool: scope.mounts.get(mount).map_or(0, |m| m.pool),
        });
    }
}
