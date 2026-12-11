use super::{Candidate, Session, encode};
use std::collections::HashSet;
use std::path::PathBuf;

/// Deliver the agent's space negotiation warnings to current candidates'
/// owners, at most once per path in a wake-up.
pub fn negotiate(
    session: &Session,
    candidates: &[Candidate],
    find: &dyn Fn(&PathBuf) -> Option<usize>,
    requests: Vec<Result<(PathBuf, String), String>>,
    asked: &mut HashSet<PathBuf>,
) {
    for request in requests {
        let target = request.and_then(|(path, reason)| match find(&path) {
            Some(index) => Ok((&candidates[index], reason)),
            None => Err(format!("{} is not a current candidate", encode(&path))),
        });
        match target {
            Ok((candidate, _)) if !asked.insert(candidate.path.clone()) => {}
            Ok((candidate, reason)) => {
                let path = encode(&candidate.path);
                let reason =
                    format!("Janise's agent asks about the space used by {path}: {reason}");
                session.warn(candidate, &reason);
            }
            Err(e) => eprintln!("janise: skipped agent warning: {e}"),
        }
    }
}
