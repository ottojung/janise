use super::{Candidate, Rated, Session};

pub(super) fn score(entry: &Rated) -> f64 {
    let bytes = entry.measured.unwrap_or_default().0;
    bytes as f64 / (entry.rank.cost() * (1 + entry.recent) as f64)
}

pub fn pick(
    session: &Session,
    candidates: &[Candidate],
    rated: &[Rated],
    minimum: u64,
) -> Option<usize> {
    let mut eligible: Vec<_> = rated
        .iter()
        .filter(|r| r.measured.is_some_and(|(b, _)| b >= minimum))
        .collect();
    let best = eligible.iter().map(|r| score(r)).max_by(f64::total_cmp)?;
    eligible.retain(|r| score(r) == best);
    if eligible.len() == 1 {
        return Some(eligible[0].index);
    }
    eligible
        .into_iter()
        .map(|r| (r.index, session.world.atime(&candidates[r.index].path)))
        .min_by(|(a, t), (b, u)| {
            t.cmp(u)
                .then_with(|| candidates[*a].path.cmp(&candidates[*b].path))
        })
        .map(|(index, _)| index)
}
