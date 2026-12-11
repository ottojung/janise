use super::session::{Effective, Session};
use super::{Candidate, Paths, bin, registry};
use registry::retention;

pub enum Attempt {
    Deleted,
    Contents,
    Failed,
    Changed,
    Abort,
}

/// In an exclusive registry transaction, confirm the decision still holds,
/// move the candidate into the bin and start the retention clock of the
/// registrations it removes. Then empty it from the bin and notify.
pub fn attempt(
    session: &mut Session,
    candidate: &Candidate,
    paths: &Paths,
    effective: &Effective,
    reason: &str,
) -> Attempt {
    let Some(bin) = session.bins.for_candidate(candidate, &paths.registry()) else {
        return Attempt::Failed;
    };
    let mut moved = None;
    let decided = registry::exclusively(&paths.registry(), |database| {
        if registry::read(database)? != session.items {
            return Ok(Attempt::Changed);
        }
        let transfer = match bin::transfer(session, candidate, &bin) {
            Ok(transfer) => transfer,
            Err(e) => {
                eprintln!("janise: cannot move {}: {e}", candidate.path.display());
                return Ok(Attempt::Failed);
            }
        };
        let retained = transfer.retained;
        moved = Some(transfer);
        if retained {
            return Ok(Attempt::Contents);
        }
        retention::start(database, &candidate.path, retention::now())?;
        Ok(Attempt::Deleted)
    });
    let Some(moved) = moved else {
        return decided.unwrap_or_else(|e| bin::abort(&e));
    };
    session.finish_move(candidate, effective, reason, moved.entries, moved.retained);
    decided.unwrap_or_else(|e| {
        eprintln!("janise: recording deletion failed: {e}");
        Attempt::Deleted
    })
}
