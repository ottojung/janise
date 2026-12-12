use super::{Candidate, HashSet, Mode, RunOptions, Session, agent, measure, warn_once};
use super::{collect::Ctx, pool::Pool};
use std::path::PathBuf;

pub fn available(ctx: &Ctx) -> Option<u64> {
    let pool = ctx.pool;
    measure(ctx.world, pool.id, &pool.rep, ctx.dry).filter(|&bytes| {
        matches!(
            ctx.options.mode_at(bytes, ctx.config),
            Some(Mode::Light | Mode::Critical)
        )
    })
}

/// Return the chosen target after consulting the selected policy and rechecking pressure.
pub fn choose(
    session: &mut Session,
    candidates: &mut [Candidate],
    first: usize,
    available: u64,
    pool: &Pool,
    (warned, asked): (&mut HashSet<PathBuf>, &mut HashSet<PathBuf>),
    options: RunOptions,
) -> Option<(usize, u64)> {
    let config = session.config;
    let mode = options.mode_at(available, config)?;
    if mode == Mode::Light {
        warn_once(session, &candidates[first], warned);
    }
    let mut choice = first;
    if options.asks_agent(mode) {
        let fallback = (options.agent.is_none()).then_some(first);
        let Some(chosen) =
            agent::consult(session, candidates, fallback, available, &pool.rep, asked)
        else {
            println!("janise: the agent abstained or did not provide an eligible choice");
            return None;
        };
        choice = chosen;
    }
    let now = measure(session.world, pool.id, &pool.rep, session.dry)?;
    match options.mode_at(now, config)? {
        Mode::Warning => return None,
        Mode::Critical if options.agent != Some(true) => choice = first,
        Mode::Light => warn_once(session, &candidates[choice], warned),
        _ => {}
    }
    Some((choice, now))
}
