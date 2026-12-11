mod rank;
mod ties;

use super::session::Effective;
use super::session::Session;
use super::{Candidate, Loss, NOTICE_FILE, Valuation, World};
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
    // An unregistered candidate suffices without running any valuation.
    let unregistered = open.clone().filter(|&i| candidates[i].chain.is_empty());
    if let Some(index) = unregistered.min_by(by_path) {
        return Some(index);
    }
    let ranked: Vec<(rank::Rank, usize)> = open
        .filter_map(|i| rank::rank(&session.effective(&candidates[i])).map(|r| (r, i)))
        .collect();
    let best = ranked.iter().map(|r| r.0).min()?;
    let tied: Vec<usize> = ranked.iter().filter(|r| r.0 == best).map(|r| r.1).collect();
    match best.negligible() || tied.len() == 1 {
        true => tied.into_iter().min_by(by_path),
        false => ties::break_tie(session.world, candidates, tied),
    }
}

/// Whether a candidate is eligible at all: not infinitely valued.
pub fn eligible(effective: &Effective) -> bool {
    rank::rank(effective).is_some()
}

/// A directory holding only its own deletion notice is already cleared.
pub fn cleared(candidate: &Candidate) -> bool {
    if !candidate.directory {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(&candidate.path) else {
        return false;
    };
    let names: Vec<_> = entries.take(2).flatten().map(|e| e.file_name()).collect();
    names.len() == 1 && names[0] == NOTICE_FILE
}
