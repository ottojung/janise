mod decision;
mod discovery;
mod purge;

use super::act::prompt;
use super::collect::Ctx;
use super::{
    Bins, Candidate, Entry, HashSet, Item, Mode, Session, Valuation, act, choose, discover, encode,
    hooks, load, measure, select, valuation,
};

/// One deletion decision on a pool.
pub enum Outcome {
    Go,
    PoolDone,
    StopWake,
}

pub fn step(ctx: &mut Ctx, bins: &mut Bins) -> Outcome {
    let Some((available, mode)) = super::choose::available(ctx, bins) else {
        return Outcome::PoolDone;
    };
    if mode == Mode::Critical
        && let Some(outcome) = purge::next(ctx, bins)
    {
        return outcome;
    }
    decision::decide(ctx, bins, available, mode)
}
