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

/// An unregistered candidate already has the lowest possible value, so it
/// is taken without running any valuation; otherwise candidates are valued in
/// path order until one turns out default-lowest or all are ranked.
fn pick(
    session: &mut Session,
    candidates: &[Candidate],
    excluded: &HashSet<usize>,
) -> Option<usize> {
    let by_path = |a: &usize, b: &usize| candidates[*a].path.cmp(&candidates[*b].path);
    let mut open: Vec<usize> = (0..candidates.len())
        .filter(|i| !excluded.contains(i))
        .collect();
    open.sort_by(by_path);
    if let Some(&index) = open.iter().find(|&&i| candidates[i].chain.is_empty()) {
        return Some(index);
    }
    let mut ranked = Vec::new();
    for index in open {
        match rank::rank(&session.effective(&candidates[index])) {
            Some(rank) if !rank.valued() => return Some(index),
            Some(rank) => ranked.push((rank, index)),
            None => {}
        }
    }
    let best = ranked.iter().map(|r| r.0).min()?;
    let tied: Vec<usize> = ranked.iter().filter(|r| r.0 == best).map(|r| r.1).collect();
    match best.negligible() || tied.len() == 1 {
        true => tied.into_iter().min_by(by_path),
        false => ties::break_tie(session.world, candidates, tied),
    }
}
