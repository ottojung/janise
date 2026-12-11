mod cleared;
mod rank;
mod ties;

use super::session::Effective;
use super::session::Session;
use super::{Candidate, Loss, NOTICE_FILE, Valuation, World};
pub use cleared::{cleared, eligible};
use std::collections::HashSet;

/// The first eligible candidate in deterministic order, if any.
pub fn first(session: &mut Session, candidates: &[Candidate]) -> Option<usize> {
    let mut excluded = HashSet::new();
    loop {
        let pick = pick(session, candidates, &excluded)?;
        if !cleared(&candidates[pick]) {
            return Some(pick);
        }
        excluded.insert(pick);
    }
}

fn pick(
    session: &mut Session,
    candidates: &[Candidate],
    excluded: &HashSet<usize>,
) -> Option<usize> {
    let open = (0..candidates.len()).filter(|i| !excluded.contains(i));
    let by_path = |a: &usize, b: &usize| candidates[*a].path.cmp(&candidates[*b].path);
    // An unregistered candidate is in the lowest group without any valuation;
    // only registrations preceding it by path could precede it in that group.
    let unregistered = open.clone().filter(|&i| candidates[i].chain.is_empty());
    let unregistered = unregistered.min_by(by_path);
    let precedes =
        |i: &usize| unregistered.is_none_or(|u| candidates[*i].path < candidates[u].path);
    let ranked: Vec<(rank::Rank, usize)> = open
        .filter(precedes)
        .filter_map(|i| rank::rank(&session.effective(&candidates[i])).map(|r| (r, i)))
        .collect();
    let best = ranked.iter().map(|r| r.0).min();
    if let Some(index) = unregistered.filter(|_| best.is_none_or(|b| b.valued())) {
        return Some(index);
    }
    let best = best?;
    let tied: Vec<usize> = ranked.iter().filter(|r| r.0 == best).map(|r| r.1).collect();
    match best.negligible() || tied.len() == 1 {
        true => tied.into_iter().min_by(by_path),
        false => ties::break_tie(session.world, candidates, tied),
    }
}
