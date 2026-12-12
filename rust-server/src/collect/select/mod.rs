mod cleared;
mod rank;
mod ties;

use super::session::Effective;
use super::session::Session;
use super::{Candidate, Loss, Valuation, World, bin, hooks};
pub use cleared::{cleared, eligible};
use std::collections::HashSet;

/// The first eligible candidate in deterministic order, if any.
pub fn first(session: &mut Session, candidates: &mut [Candidate]) -> Option<usize> {
    let mut excluded = HashSet::new();
    loop {
        let pick = pick(session, candidates, &excluded)?;
        if !cleared(session, &candidates[pick]) {
            return Some(pick);
        }
        excluded.insert(pick);
    }
}

/// Candidates are ranked in path order, valuing only registered ones, and
/// the first with the lowest possible rank is taken without valuing the rest.
fn pick(
    session: &mut Session,
    candidates: &mut [Candidate],
    excluded: &HashSet<usize>,
) -> Option<usize> {
    let by_path = |a: &usize, b: &usize| candidates[*a].path.cmp(&candidates[*b].path);
    let mut open: Vec<usize> = (0..candidates.len())
        .filter(|i| !excluded.contains(i))
        .collect();
    open.sort_by(by_path);
    let mut ranked = Vec::new();
    for index in open {
        let Some(target) = session.target(&candidates[index]) else {
            continue;
        };
        candidates[index] = target;
        match rank::rank(&session.effective(&candidates[index])) {
            Some(rank) if rank.negligible() => return Some(index),
            Some(rank) => ranked.push((rank, index)),
            None => {}
        }
    }
    let best = ranked.iter().map(|r| r.0).min()?;
    let tied: Vec<usize> = ranked.iter().filter(|r| r.0 == best).map(|r| r.1).collect();
    match tied.len() {
        1 => Some(tied[0]),
        _ => ties::break_tie(session.world, candidates, tied),
    }
}
