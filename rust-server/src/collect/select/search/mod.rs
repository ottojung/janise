mod best;
mod following;
mod sample;
use super::{Candidate, Loss, Rated, Selection, Session, estimate};
use std::collections::HashSet;

pub fn choose(
    session: &Session,
    candidates: &[Candidate],
    mut rated: Vec<Rated>,
    goal: u64,
) -> Option<Selection> {
    rated.sort_by(|a, b| {
        a.recent
            .cmp(&b.recent)
            .then_with(|| a.rank.cost().total_cmp(&b.rank.cost()))
            .then_with(|| candidates[a.index].path.cmp(&candidates[b.index].path))
    });
    let useful = goal.div_ceil(8).max(1);
    let mut visited = HashSet::new();
    let mut width = 8.min(rated.len());
    loop {
        sample::measure(session, candidates, &mut rated, width, goal, &mut visited);
        if let Some(index) = best::pick(session, candidates, &rated, useful) {
            return Some(following::selection(&rated, index, useful));
        }
        if visited.len() == rated.len() {
            break;
        }
        width = (width * 2).min(rated.len());
    }
    // If cheap partial scans found no useful target, expand the incomplete scans.
    for entry in rated
        .iter_mut()
        .filter(|r| r.measured.is_some_and(|(_, done)| !done))
    {
        entry.measured = Some(estimate::estimate(
            session,
            &candidates[entry.index],
            goal,
            65536,
        ));
    }
    let first = best::pick(session, candidates, &rated, useful)
        .or_else(|| best::pick(session, candidates, &rated, 0))?;
    Some(following::selection(&rated, first, useful))
}
