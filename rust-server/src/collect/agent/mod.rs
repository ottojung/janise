mod input;
mod listed;
mod report;

use super::registry::encode;
use super::session::Effective;
use super::session::Session;
use super::{Candidate, Config, Valuation, hooks, progress, select};
use hooks::Answer;

/// An invalid or failed recommendation cannot veto the deterministic choice.
pub fn consult(
    session: &mut Session,
    candidates: &mut [Candidate],
    fallback: usize,
    available: u64,
    available_on: &std::path::Path,
) -> usize {
    let Some(script) = &session.config.agent_script else {
        return fallback;
    };
    let listed = listed::eligible(session, candidates);
    let input = input::input(session, candidates, &listed, available, available_on);
    let answer = match report::consult(script, &input, session.config, available_on) {
        Ok(answer) => answer,
        Err(e) => {
            eprintln!("janise: agent failed: {e}; using deterministic choice");
            return fallback;
        }
    };
    report::decision(&answer);
    listed
        .iter()
        .map(|l| l.0)
        .find(|&i| candidates[i].path == answer.choice)
        .unwrap_or_else(|| {
            eprintln!(
                "janise: agent chose {}, not an eligible candidate; using deterministic choice",
                encode(&answer.choice)
            );
            fallback
        })
}
