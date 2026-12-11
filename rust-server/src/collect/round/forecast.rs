use super::pool::Pool;
use super::reasons::forecast;
use super::{
    Bins, Config, HashSet, Item, Mode, Mount, Run, Session, World, agent, discover, measure, select,
};

/// Warning-only band on one pool: warn the predicted next victim, if it
/// is a directory, without deleting.
pub fn predict(
    world: &dyn World,
    config: &Config,
    items: &[Item],
    mounts: &[Mount],
    pool: &Pool,
    bins: &mut Bins,
    run: Run,
) -> bool {
    let mut candidates = discover(
        &config.root,
        mounts,
        &pool.targets,
        &bins.paths(),
        items,
        &HashSet::new(),
    );
    let mut session = Session::new(world, config, items, run.dry, bins);
    let Some(first) = select::first(&mut session, &mut candidates) else {
        return false;
    };
    let mut index = first;
    if run.options.asks_agent(Mode::Warning) {
        let Some(available) = measure(world, pool.id, &pool.rep, run.dry) else {
            return false;
        };
        let result = agent::consult(
            &mut session,
            &mut candidates,
            None,
            available,
            &pool.rep,
            &mut HashSet::new(),
        );
        let Some(chosen) = result else {
            return false;
        };
        index = chosen;
    }
    if candidates[index].directory {
        let reason = forecast(&mut session, &candidates[index]);
        session.warn(&candidates[index], &reason);
    }
    run.options.one
}
