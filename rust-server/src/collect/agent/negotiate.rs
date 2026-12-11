use super::{Candidate, Session, encode};
use std::path::PathBuf;

/// Deliver one space negotiation warning to a current candidate's owner.
pub fn negotiate(
    session: &Session,
    candidates: &[Candidate],
    find: &dyn Fn(&PathBuf) -> Option<usize>,
    request: Result<(PathBuf, String), String>,
) {
    let target = request.and_then(|(path, reason)| match find(&path) {
        Some(index) => Ok((&candidates[index], reason)),
        None => Err(format!("{} is not a current candidate", encode(&path))),
    });
    match target {
        Ok((candidate, reason)) => {
            let path = encode(&candidate.path);
            let reason = format!("Janise's agent asks about the space used by {path}: {reason}");
            session.warn(candidate, &reason);
        }
        Err(e) => eprintln!("janise: skipped agent warning: {e}"),
    }
}
