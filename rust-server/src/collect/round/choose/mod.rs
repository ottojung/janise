mod goal;
mod plan;
use super::collect::Ctx;
use super::{Bins, Candidate, Mode, Session, agent, measure, select};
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

pub fn choose(
    ctx: &mut Ctx,
    session: &mut Session,
    candidates: &mut [Candidate],
    available_bytes: u64,
    mode: Mode,
) -> Option<(usize, u64, Mode)> {
    let goal = goal(ctx, session.bins, available_bytes, mode);
    let choice = plan::pick(ctx, session, candidates, available_bytes, mode, goal)?;
    let (now, measured_mode) = available(ctx, session.bins)?;
    Some((choice, now, measured_mode))
}
