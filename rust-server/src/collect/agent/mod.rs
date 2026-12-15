mod input;
mod listed;
mod report;
mod validated;

use super::registry::encode;
use super::session::Effective;
use super::session::Session;
use super::{Candidate, Config, Valuation, hooks, progress, select};
use hooks::Answer;

/// An invalid or failed recommendation cannot veto the deterministic choice.
pub fn consult(
    session: &mut Session,
    candidates: &mut [Candidate],
    selection: &select::Selection,
    available: u64,
    available_on: &std::path::Path,
) -> Option<Vec<usize>> {
    let Some(script) = &session.config.agent_script else {
        return None;
    };
    let listed = listed::eligible(session, candidates);
    let input = input::input(
        session,
        candidates,
        &listed,
        selection,
        available,
        available_on,
    );
    let answer = match report::consult(script, &input, session.config, available_on) {
        Ok(answer) => answer,
        Err(e) => {
            eprintln!("janise: agent failed: {e}; using deterministic choice");
            return None;
        }
    };
    validated::choices(&answer, candidates, &listed)
}
