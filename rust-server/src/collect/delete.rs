use super::session::{Effective, Session};
use super::{Candidate, Paths, bin, encode, registry};

pub enum Attempt {
    Deleted,
    Failed,
    Changed,
    Abort,
}

/// Under the registry lock, confirm the decision still holds and move the
/// candidate into the bin. Then empty it from the bin and notify.
pub fn attempt(
    session: &Session,
    candidate: &Candidate,
    paths: &Paths,
    effective: &Effective,
    reason: &str,
) -> Attempt {
    let lock = match registry::exclusive(&paths.registry_lock()) {
        Ok(lock) => lock,
        Err(e) => return abort(&e),
    };
    match registry::read(&paths.registry()) {
        Ok(latest) if latest == session.items => {}
        Ok(_) => return Attempt::Changed,
        Err(e) => return abort(&e),
    }
    let path = encode(&candidate.path);
    let moved = match bin::move_in(&candidate.path, &session.config.bin) {
        Ok(moved) => moved,
        Err(e) => {
            eprintln!("janise: cannot delete {path}: {e}");
            return Attempt::Failed;
        }
    };
    drop(lock);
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
