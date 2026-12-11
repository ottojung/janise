use super::pool::Pool;
use super::reasons::forecast;
use super::{Bins, Candidate, Config, Dry, HashSet, Item, Mount, Session, World, discover, select};
use std::path::PathBuf;

/// Warning-only band on one pool: warn the predicted next victim, if it
/// is a directory, without deleting.
pub fn predict(
    world: &dyn World,
    config: &Config,
    items: &[Item],
    mounts: &[Mount],
    pool: &Pool,
    bins: &mut Bins,
    dry: Option<&Dry>,
) -> bool {
    let bin_paths = bins.paths();
    let mut session = Session::new(world, config, items, dry, &mut *bins);
    let mut candidates = discover(
        &config.root,
        mounts,
        &pool.targets,
        &bin_paths,
        items,
        &HashSet::new(),
    );
    if let Some(index) =
        select::first(&mut session, &mut candidates).filter(|&i| candidates[i].directory)
    {
        let reason = forecast(&mut session, &candidates[index]);
        session.warn(&candidates[index], &reason);
    }
    false
}

/// Warn a directory once per wake-up under light pressure.
pub fn warn_once(session: &mut Session, candidate: &Candidate, warned: &mut HashSet<PathBuf>) {
    if candidate.directory && warned.insert(candidate.path.clone()) {
        let reason = forecast(session, candidate);
        session.warn(candidate, &reason);
    }
}
