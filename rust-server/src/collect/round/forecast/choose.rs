use super::{Candidate, HashSet, Mode, Pool, Run, Session, agent, measure};

pub fn candidate(
    session: &mut Session,
    candidates: &mut [Candidate],
    first: usize,
    pool: &Pool,
    run: Run,
) -> Option<usize> {
    if !run.options.asks_agent(Mode::Warning) {
        return Some(first);
    }
    let available = measure(session.world, pool.id, &pool.rep, run.dry)?;
    Some(agent::consult(
        session,
        candidates,
        first,
        available,
        &pool.rep,
        &mut HashSet::new(),
    ))
}
