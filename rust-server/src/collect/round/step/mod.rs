mod decision;
mod discovery;
mod purge;

use super::act::prompt;
use super::collect::Ctx;
use super::{
    Bins, Candidate, Entry, HashSet, Item, Mode, Session, Valuation, act, bin, choose, discover,
    encode, hooks, load, measure, select, valuation,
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
    if mode == Mode::Critical {
        if let Some(outcome) = purge::next(ctx, bins) {
            return outcome;
        }
        if ctx.interactive.is_none() && bins.staged.iter().any(|e| e.pool == ctx.pool.id) {
            eprintln!(
                "janise: bin entries remain after failed purges; deferring unbinned deletion"
            );
            return Outcome::PoolDone;
        }
    }
    decision::decide(ctx, bins, available, mode)
}
