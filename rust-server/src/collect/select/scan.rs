use super::{Candidate, Rated, Selection, Session, cleared, estimate, rank, search};

/// Select within the least-loss tier, considering useful allocated bytes.
pub fn first(session: &mut Session, candidates: &mut [Candidate], goal: u64) -> Option<Selection> {
    let mut order: Vec<_> = (0..candidates.len()).collect();
    order.sort_by(|&a, &b| candidates[a].path.cmp(&candidates[b].path));
    let mut rated = Vec::new();
    let mut fast_checked = false;
    for index in order {
        let Some(target) = session.target(&candidates[index]) else {
            continue;
        };
        candidates[index] = target;
        let candidate = &candidates[index];
        let Some(rank) = rank::rank(&session.effective(candidate)) else {
            continue;
        };
        if cleared(session, candidate) {
            continue;
        }
        let recent = session.recent(candidate);
        let measured = (rank.negligible() && recent == 0 && !fast_checked).then(|| {
            fast_checked = true;
            estimate::estimate(session, candidate, goal, 2048)
        });
        if measured.is_some_and(|(bytes, _)| bytes >= goal) {
            return Some(Selection {
                first: index,
                following: vec![],
                estimates: vec![(index, goal)],
            });
        }
        rated.push(Rated {
            index,
            rank,
            recent,
            measured,
        });
    }
    let tier = rated.iter().map(|r| r.rank.tier()).min()?;
    rated.retain(|r| r.rank.tier() == tier);
    search::choose(session, candidates, rated, goal)
}
