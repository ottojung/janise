mod choose;

use super::act::retain;
use super::pool::Pool;
use super::reasons::forecast;
use super::{
    Bins, Candidate, Config, HashSet, Item, Mode, Mount, Run, Session, World, agent, discover,
    measure, select,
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
    retain(run.interactive, &mut candidates, items);
    let mut session =
        Session::new(world, config, items, run.dry, bins).interactive(run.options.interactive);
    let Some(first) = select::first(&mut session, &mut candidates) else {
        return false;
    };
    let Some(index) = choose::candidate(&mut session, &mut candidates, first, pool, run) else {
        return false;
    };
    if candidates[index].directory {
        let reason = forecast(&mut session, &candidates[index]);
        session.warn(&candidates[index], &reason);
    }
    run.options.one
}
