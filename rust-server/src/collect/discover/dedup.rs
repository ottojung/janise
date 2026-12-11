use super::aliases::coordinate;
use super::{Candidate, Mount};
use std::collections::HashSet;
use std::path::PathBuf;

/// Sort by filesystem coordinates, not inode: separate hard links remain
/// separate entries. Overlapping aliases are one physical deletion region.
/// Conflicting lexical registrations make that region ambiguous; leave it alone.
pub fn dedup(found: Vec<Candidate>, skip: &HashSet<PathBuf>, mounts: &[Mount]) -> Vec<Candidate> {
    let skipped: Vec<_> = skip.iter().filter_map(|p| coordinate(p, mounts)).collect();
    let mut mapped: Vec<_> = found
        .into_iter()
        .filter_map(|c| Some((coordinate(&c.path, mounts)?, c)))
        .filter(|((pool, path), _)| {
            !skipped
                .iter()
                .any(|(p, s)| p == pool && (path.starts_with(s) || s.starts_with(path)))
        })
        .collect();
    mapped.sort_by(|(a, x), (b, y)| a.cmp(b).then_with(|| x.path.cmp(&y.path)));
    let mut result = Vec::new();
    let mut remaining = mapped.as_slice();
    while let Some(((pool, source), first)) = remaining.first() {
        let count = remaining
            .iter()
            .take_while(|((p, path), _)| p == pool && path.starts_with(source))
            .count();
        if remaining[..count]
            .iter()
            .all(|(_, c)| c.registration == first.registration)
        {
            result.push(first.clone());
        } else {
            eprintln!(
                "janise: conflicting registrations through aliases of {}; leaving them alone",
                first.path.display()
            );
        }
        remaining = &remaining[count..];
    }
    result
}
