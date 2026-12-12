use super::{Candidate, Effective, Session, bin, hooks, rank};

/// Whether a candidate is eligible at all: not infinitely valued.
pub fn eligible(effective: &Effective) -> bool {
    rank::rank(effective).is_some()
}

/// A directory holding only its own deletion notice is already cleared.
pub fn cleared(session: &Session, candidate: &Candidate) -> bool {
    if let Some(children) = bin::mount_children(session, candidate) {
        return children.is_empty();
    }
    candidate.directory && hooks::only_notice(&candidate.path)
}
