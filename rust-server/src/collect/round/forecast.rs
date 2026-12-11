use super::{Candidate, Config, HashSet, Item, Session, World, discover, select};
use std::path::PathBuf;

/// Warning-only band: warn the predicted next victim without deleting.
pub fn predict(world: &dyn World, config: &Config, items: &[Item], available: u64) {
    let mut session = Session::new(world, config, items);
    let candidates = discover(&config.root, &config.bin, items, &HashSet::new());
    if let Some(index) = select::first(&mut session, &candidates) {
        let reason = forecast(&mut session, &candidates[index], available);
        session.warn(&candidates[index], &reason);
    }
}

/// Warn a directory once per wake-up under light pressure.
pub fn warn_once(
    session: &mut Session,
    candidate: &Candidate,
    available: u64,
    warned: &mut HashSet<PathBuf>,
) {
    if candidate.directory && warned.insert(candidate.path.clone()) {
        let reason = forecast(session, candidate, available);
        session.warn(candidate, &reason);
    }
}

fn forecast(session: &mut Session, candidate: &Candidate, available: u64) -> String {
    let config = session.config;
    let valuation = session.effective(candidate).describe(session.items);
    format!(
        "Janise may delete {} soon if free space on {} stays low: {available} \
         bytes are available, and Janise deletes below {} bytes. {valuation}",
        candidate.path.display(),
        config.root.display(),
        config.space_limit_light,
    )
}
