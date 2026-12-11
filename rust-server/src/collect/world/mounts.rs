use super::Mount;
use super::parse::parse;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// The directory mounts at or beneath `root`, from `/proc/self/mountinfo`.
/// A later mount stacked on the same point shadows the earlier one. When
/// `root` is not itself a mount point, it stands for its containing mount.
pub fn mounts(root: &Path) -> Vec<Mount> {
    let mut by_point: HashMap<PathBuf, Mount> = HashMap::new();
    let parsed = std::fs::read("/proc/self/mountinfo").ok().and_then(|text| {
        text.split(|b| *b == b'\n')
            .filter(|line| !line.is_empty())
            .map(parse)
            .collect::<Option<Vec<_>>>()
    });
    let Some(parsed) = parsed else {
        eprintln!("janise: cannot read mount topology; skipping wake-up");
        return Vec::new();
    };
    for mount in parsed {
        by_point.insert(mount.point.clone(), mount);
    }
    let all: Vec<Mount> = by_point.into_values().collect();
    let mut found: Vec<Mount> = all
        .iter()
        .filter(|m| m.point == root || m.point.starts_with(root))
        .cloned()
        .collect();
    if !found.iter().any(|m| m.point == root) {
        let holder = all
            .iter()
            .filter(|m| root.starts_with(&m.point))
            .max_by_key(|m| m.point.components().count());
        let Some(holder) = holder else {
            return Vec::new();
        };
        let source = holder
            .source
            .join(root.strip_prefix(&holder.point).unwrap());
        found.push(Mount {
            point: root.to_path_buf(),
            source,
            pool: holder.pool,
            read_only: holder.read_only,
        });
    }
    found.sort_by(|a, b| a.point.cmp(&b.point));
    found
}
