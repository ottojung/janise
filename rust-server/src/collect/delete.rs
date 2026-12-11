use super::session::{Effective, Session};
use super::{Candidate, Paths, bin, encode, registry};
use registry::retention;

pub enum Attempt {
    Deleted,
    Failed,
    Changed,
    Abort,
}

/// In an exclusive registry transaction, confirm the decision still holds,
/// move the candidate into the bin and start the retention clock of the
/// registrations it removes. Then empty it from the bin and notify.
pub fn attempt(
    session: &Session,
    candidate: &Candidate,
    paths: &Paths,
    effective: &Effective,
    reason: &str,
) -> Attempt {
    let path = encode(&candidate.path);
    let mut moved = None;
    let decided = registry::exclusively(&paths.registry(), |database| {
        if registry::read(database)? != session.items {
            return Ok(Attempt::Changed);
        }
        match bin::move_in(&candidate.path, &session.config.bin) {
            Ok(entry) => moved = Some(entry),
            Err(e) => {
                eprintln!("janise: cannot delete {path}: {e}");
                return Ok(Attempt::Failed);
            }
        }
        retention::start(database, &candidate.path, retention::now())?;
        Ok(Attempt::Deleted)
    });
    let Some(moved) = moved else {
        return decided.unwrap_or_else(|e| abort(&e));
    };
    if let Err(e) = decided {
        eprintln!("janise: deleted {path}, but recording it failed: {e}");
    }
    println!("janise: deleted {path}: {reason}");
    if let Err(e) = bin::remove(&moved) {
        eprintln!("janise: deleted {path}, but emptying it from the bin failed: {e}");
    }
    session.notify(candidate, effective, reason);
    Attempt::Deleted
}

fn abort(error: &str) -> Attempt {
    eprintln!("janise: {error}; stopping collection until the next wake-up");
    Attempt::Abort
}
