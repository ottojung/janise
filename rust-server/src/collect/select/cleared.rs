use super::{Candidate, Effective, hooks, rank};

/// Whether a candidate is eligible at all: not infinitely valued.
pub fn eligible(effective: &Effective) -> bool {
    rank::rank(effective).is_some()
}

/// A directory holding only its own deletion notice is already cleared.
pub fn cleared(candidate: &Candidate) -> bool {
    candidate.directory && hooks::only_notice(&candidate.path)
}
