mod commit;

use super::session::{Effective, Session};
use super::{Candidate, Paths, bin, registry};
use bin::Receipt;
use std::path::PathBuf;

pub enum Attempt {
    Deleted,
    Contents(Vec<PathBuf>),
    Failed,
    Changed,
    Abort,
}

/// Confirm the registration snapshot before the move. Each bin receipt is
/// made durable first, so even an interrupted transfer has its valuation.
pub fn attempt(
    session: &mut Session,
    candidate: &Candidate,
    paths: &Paths,
    effective: &Effective,
    (reason, permanent): (&str, bool),
) -> Attempt {
    let Some(bin) = session.bins.for_candidate(candidate, &paths.registry()) else {
        return Attempt::Failed;
    };
    let receipt = Receipt {
        original: candidate.path.clone(),
        registration: effective
            .registration
            .map(|i| session.items[i].path.clone()),
        value: effective.valuation(),
    };
    let (decided, moved) =
        commit::move_candidate(session, candidate, &paths.registry(), &bin, &receipt);
    let Some(moved) = moved else {
        return decided.unwrap_or_else(|e| bin::abort(&e));
    };
    session.finish_move(
        candidate,
        effective,
        reason,
        &moved,
        (permanent && decided.is_ok(), &paths.registry()),
    );
    decided.unwrap_or_else(|e| bin::abort(&e))
}
