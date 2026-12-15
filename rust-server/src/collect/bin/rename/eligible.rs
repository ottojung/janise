use super::{Candidate, NOTICE_FILE, PathBuf, Session, discover_entries};
use std::collections::HashSet;

/// A mount-root batch may only take direct children admitted by discovery.
/// This preserves alias conflicts and partitions around protected descendants.
pub fn mount_children(session: &Session, candidate: &Candidate) -> Option<HashSet<PathBuf>> {
    if candidate.path != candidate.mount {
        return None;
    }
    let mounts = session.world.mounts(&session.config.root);
    let targets = mounts
        .iter()
        .filter(|m| m.pool == candidate.pool && !m.read_only)
        .map(|m| m.point.clone())
        .collect();
    let children = discover_entries(
        &session.config.root,
        &mounts,
        &targets,
        &session.bins.paths(),
        session.items,
        &HashSet::new(),
    );
    Some(
        children
            .into_iter()
            .filter(|c| {
                c.mount == candidate.mount
                    && c.registration == candidate.registration
                    && c.path.parent() == Some(candidate.path.as_path())
                    && c.path.file_name() != Some(std::ffi::OsStr::new(NOTICE_FILE))
                    && session.allowed(c)
            })
            .map(|c| c.path)
            .collect(),
    )
}

/// The directory fallback must leave every independently governed region in place.
pub(super) fn protected(session: &Session) -> HashSet<PathBuf> {
    let mut protected = session.bins.paths();
    protected.extend(session.items.iter().map(|item| item.path.clone()));
    protected.extend(
        session
            .world
            .mounts(&session.config.root)
            .into_iter()
            .map(|m| m.point),
    );
    protected
}
