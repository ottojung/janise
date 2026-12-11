use super::{Candidate, Effective, Session, select};

/// Send only the actual, eligible deletion targets to the agent.
pub fn eligible(session: &mut Session, candidates: &mut [Candidate]) -> Vec<(usize, Effective)> {
    candidates
        .iter_mut()
        .enumerate()
        .filter_map(|(index, candidate)| {
            *candidate = session.target(candidate)?;
            (!select::cleared(candidate)).then(|| (index, session.effective(candidate)))
        })
        .filter(|(_, effective)| select::eligible(effective))
        .collect()
}
