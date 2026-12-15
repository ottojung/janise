use super::{Candidate, HashSet, Rated, Session, estimate};

/// Evenly spaced positions in the recovery/history order, then double coverage.
pub fn measure(
    session: &Session,
    candidates: &[Candidate],
    rated: &mut [Rated],
    width: usize,
    goal: u64,
    visited: &mut HashSet<usize>,
) {
    for i in 0..width {
        let position = i * (rated.len() - 1) / width.saturating_sub(1).max(1);
        if !visited.insert(position) {
            continue;
        }
        let entry = &mut rated[position];
        if entry.measured.is_none() {
            entry.measured = Some(estimate::estimate(
                session,
                &candidates[entry.index],
                goal,
                2048,
            ));
        }
    }
}
