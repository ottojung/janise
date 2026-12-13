use super::{Bins, Candidate, HashSet, Mode, RunOptions, Session, agent, measure, warn_once};
use super::{collect::Ctx, pool::Pool};
use std::path::PathBuf;

pub fn available(ctx: &Ctx, bins: &Bins) -> Option<(u64, Mode)> {
    let pool = ctx.pool;
    let measured = measure(ctx.world, pool.id, &pool.rep, ctx.dry)?;
    let effective = measured
        .saturating_add(bins.staged_bytes(pool.id))
        .saturating_add(ctx.bin_credit);
    match ctx.options.mode_at(measured, effective, ctx.config)? {
        mode @ (Mode::Light | Mode::Critical) => Some((measured, mode)),
        _ => None,
    }
}

/// Return the chosen target after consulting the selected policy and rechecking pressure.
pub fn choose(
    session: &mut Session,
    candidates: &mut [Candidate],
    first: usize,
    (available, mode): (u64, Mode),
    pool: &Pool,
    (warned, asked): (&mut HashSet<PathBuf>, &mut HashSet<PathBuf>),
    (options, bin_credit): (RunOptions, u64),
) -> Option<(usize, u64, Mode)> {
    let config = session.config;
    if mode == Mode::Light {
        warn_once(session, &candidates[first], warned);
    }
    let choice = if options.asks_agent(mode) {
        agent::consult(session, candidates, first, available, &pool.rep, asked)
    } else {
        first
    };
    let now = measure(session.world, pool.id, &pool.rep, session.dry)?;
    let effective = now
        .saturating_add(session.bins.staged_bytes(pool.id))
        .saturating_add(bin_credit);
    let measured_mode = options.mode_at(now, effective, config)?;
    let mut choice = choice;
    match measured_mode {
        Mode::Warning => return None,
        Mode::Critical if options.agent != Some(true) => choice = first,
        Mode::Light => warn_once(session, &candidates[choice], warned),
        _ => {}
    }
    Some((choice, now, measured_mode))
}
