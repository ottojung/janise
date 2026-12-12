use super::{Candidate, Effective, Session, select};

/// Send only the actual, eligible deletion targets to the agent.
pub fn eligible(session: &mut Session, candidates: &mut [Candidate]) -> Vec<(usize, Effective)> {
    candidates
        .iter_mut()
        .enumerate()
        .filter_map(|(index, candidate)| {
            *candidate = session.target(candidate)?;
            let effective = session.effective(candidate);
            (select::eligible(&effective) && !select::cleared(session, candidate))
                .then_some((index, effective))
        })
        .collect()
}
