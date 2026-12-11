mod input;
mod listed;
mod negotiate;

use super::registry::encode;
use super::session::Effective;
use super::session::Session;
use super::{Candidate, Choice, Valuation, hooks, select};
use std::collections::HashSet;
use std::path::PathBuf;

/// Ask the agent under light pressure. `None` means it abstained; any
/// failure or invalid choice falls back to the deterministic candidate.
pub fn consult(
    session: &mut Session,
    candidates: &mut [Candidate],
    fallback: usize,
    available: u64,
    available_on: &std::path::Path,
    asked: &mut HashSet<PathBuf>,
) -> Option<usize> {
    let Some(script) = &session.config.agent_script else {
        return Some(fallback);
    };
    let listed = listed::eligible(session, candidates);
    let input = input::input(session, candidates, &listed, available, available_on);
    let answer = match hooks::consult(script, &input, session.config) {
        Ok(answer) => answer,
        Err(e) => {
            eprintln!("janise: agent failed, using deterministic order: {e}");
            return Some(fallback);
        }
    };
    let find = |path: &PathBuf| {
        listed
            .iter()
            .map(|l| l.0)
            .find(|&i| candidates[i].path == *path)
    };
    negotiate::negotiate(session, candidates, &find, answer.warn, asked);
    match answer.choice {
        Choice::Abstain => None,
        Choice::Delete(path) => find(&path).or_else(|| {
            eprintln!(
                "janise: agent chose {}, not an eligible candidate; using deterministic order",
                encode(&path)
            );
            Some(fallback)
        }),
    }
}
