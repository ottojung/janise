use super::pool::Pool;
use super::{Candidate, HashSet, Session, agent, measure, warn_once};
use std::path::PathBuf;

/// Under light pressure, warn the deterministic pick and consult the
/// agent; at emergency pressure, take the deterministic pick. Returns the
/// choice and the pool's available space measured for it, or `None` when
/// the agent abstained or pressure eased.
pub fn choose(
    session: &mut Session,
    candidates: &mut [Candidate],
    first: usize,
    available: u64,
    pool: &Pool,
    (warned, asked): (&mut HashSet<PathBuf>, &mut HashSet<PathBuf>),
) -> Option<(usize, u64)> {
    let config = session.config;
    let mut choice = first;
    if available > config.space_limit_emergency {
        warn_once(session, &candidates[first], warned);
        let agent = match session.dry {
            Some(dry) => {
                if config.agent_script.is_some() {
                    dry.would(
                        "consult an agent under light pressure; using deterministic order instead"
                            .into(),
                    );
                }
                Some(first)
            }
            None => agent::consult(session, candidates, first, available, &pool.rep, asked),
        };
        let Some(chosen) = agent else {
            println!("janise: the agent abstained");
            return None;
        };
        choice = chosen;
    }
    let below_light = |a: &u64| *a < config.space_limit_light;
    let now = measure(session.world, pool.id, &pool.rep, session.dry).filter(below_light)?;
    match now <= config.space_limit_emergency {
        true => choice = first,
        false => warn_once(session, &candidates[choice], warned),
    }
    Some((choice, now))
}
