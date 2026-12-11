use super::{Candidate, Effective, Session, select};

/// Send only the actual, eligible deletion targets to the agent.
pub fn eligible(session: &mut Session, candidates: &mut [Candidate]) -> Vec<(usize, Effective)> {
    let mut seen = std::collections::HashSet::new();
    candidates
        .iter_mut()
        .enumerate()
        .filter_map(|(index, candidate)| {
            *candidate = session.target(candidate)?;
            (!select::cleared(candidate) && seen.insert(candidate.path.clone()))
                .then(|| (index, session.effective(candidate)))
        })
        .filter(|(_, effective)| select::eligible(effective))
        .collect()
}
