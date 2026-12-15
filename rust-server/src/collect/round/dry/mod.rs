mod action;
use super::{Candidate, Dry, Session, bin, encode};
use std::path::PathBuf;

/// Simulate the real-space impact of a deletion or the credit of a move.
pub fn action(
    session: &Session,
    candidate: &Candidate,
    (now, permanent): (u64, bool),
    valuation: &str,
    dry: &Dry,
) -> (u64, Option<Vec<PathBuf>>) {
    if let Some(children) = bin::mount_children(session, candidate) {
        let mut children: Vec<_> = children.into_iter().collect();
        children.sort();
        let credit = children
            .iter()
            .map(|path| {
                let item = Candidate {
                    path: path.clone(),
                    ..candidate.clone()
                };
                action::report(session, &item, now, permanent, valuation, dry)
            })
            .fold(0, u64::saturating_add);
        return (credit, Some(children));
    }
    (
        action::report(session, candidate, now, permanent, valuation, dry),
        None,
    )
}
