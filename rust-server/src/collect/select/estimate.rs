use super::{Candidate, Session, bin};

pub fn estimate(session: &Session, candidate: &Candidate, goal: u64, budget: usize) -> (u64, bool) {
    let Some(children) = bin::mount_children(session, candidate) else {
        return session.world.estimate(&candidate.path, goal, budget);
    };
    let mut paths: Vec<_> = children.into_iter().collect();
    paths.sort();
    let share = (budget / paths.len().max(1)).max(1);
    let mut bytes = 0_u64;
    let mut complete = true;
    for child in paths.iter().take(budget) {
        let (amount, done) = session
            .world
            .estimate(child, goal.saturating_sub(bytes), share);
        bytes = bytes.saturating_add(amount);
        complete &= done;
        if bytes >= goal {
            return (goal, true);
        }
    }
    (bytes, complete && paths.len() <= budget)
}
