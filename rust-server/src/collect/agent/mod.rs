mod input;
mod listed;
mod negotiate;
mod report;

use super::registry::encode;
use super::session::Effective;
use super::session::Session;
use super::{Candidate, Choice, Config, Valuation, hooks, progress, select};
use hooks::Answer;
use std::collections::HashSet;
use std::path::PathBuf;

/// Ask the agent under light pressure. `None` means it abstained; any
/// failure or invalid choice falls back to the deterministic candidate.
pub fn consult(
    session: &mut Session,
    candidates: &mut [Candidate],
    fallback: Option<usize>,
    available: u64,
    available_on: &std::path::Path,
    asked: &mut HashSet<PathBuf>,
) -> Option<usize> {
    let Some(script) = &session.config.agent_script else {
        return fallback;
    };
    let listed = listed::eligible(session, candidates);
    let input = input::input(session, candidates, &listed, available, available_on);
    let answer = match report::consult(script, &input, session.config, available_on) {
        Ok(answer) => answer,
        Err(e) => {
            eprintln!("janise: agent failed: {e}");
            return fallback;
        }
    };
    report::decision(&answer);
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
                "janise: agent chose {}, not an eligible candidate",
                encode(&path)
            );
            fallback
        }),
    }
}
