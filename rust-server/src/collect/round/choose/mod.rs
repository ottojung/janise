mod goal;
use super::{Bins, Candidate, Mode, RunOptions, Session, agent, measure};
use super::{collect::Ctx, pool::Pool};
pub use goal::goal;

pub fn available(ctx: &Ctx, bins: &Bins) -> Option<(u64, Mode)> {
    let pool = ctx.pool;
    let measured = measure(ctx.world, pool.id, &pool.rep, ctx.dry)?;
    let effective = measured
        .saturating_add(bins.staged_bytes(pool.id))
        .saturating_add(ctx.bin_credit);
    let mode = ctx.options.mode_at(measured, effective, ctx.config)?;
    Some((measured, mode))
}

/// Return the chosen target after consulting the selected policy and rechecking pressure.
pub fn choose(
    session: &mut Session,
    candidates: &mut [Candidate],
    first: usize,
    (available, mode): (u64, Mode),
    pool: &Pool,
    (options, bin_credit): (RunOptions, u64),
) -> Option<(usize, u64, Mode)> {
    let config = session.config;
    let choice = if options.asks_agent(mode) {
        agent::consult(session, candidates, first, available, &pool.rep)
    } else {
        first
    };
    let now = measure(session.world, pool.id, &pool.rep, session.dry)?;
    let effective = now
        .saturating_add(session.bins.staged_bytes(pool.id))
        .saturating_add(bin_credit);
    let measured_mode = options.mode_at(now, effective, config)?;
    let choice = if measured_mode == Mode::Critical && options.agent != Some(true) {
        first
    } else {
        choice
    };
    Some((choice, now, measured_mode))
}
