mod choose;
mod dry;
mod forecast;

use super::delete::{Attempt, attempt};
use super::session::{Dry, Session};
use super::{
    Candidate, Config, Item, Paths, World, agent, discover, encode, load, measure, select,
};
pub use forecast::predict;
use forecast::{deleted, warn_once};
use std::collections::HashSet;

/// Delete one candidate at a time until available space reaches the light
/// limit. A dry run reports each deletion and counts the candidate's
/// apparent size as freed.
pub fn collect(world: &dyn World, config: &Config, paths: &Paths, dry: Option<&Dry>) {
    let (mut skip, mut warned, mut asked) = (HashSet::new(), HashSet::new(), HashSet::new());
    let below_light = |a: &u64| *a < config.space_limit_light;
    while let Some(available) = measure(world, config, dry).filter(below_light) {
        let Some(items) = load(paths, dry) else {
            return;
        };
        let mut session = Session::new(world, config, &items, dry);
        let candidates = discover(&config.root, &config.bin, &items, &skip);
        let Some(first) = select::first(&mut session, &candidates) else {
            return println!("janise: no eligible candidates remain");
        };
        let notified = (&mut warned, &mut asked);
        let chosen = choose::choose(&mut session, &candidates, first, available, notified);
        let Some((choice, now)) = chosen else { return };
        let candidate = &candidates[choice];
        let effective = session.effective(candidate);
        let valuation = effective.describe(&items);
        if let Some(dry) = dry {
            dry::delete(&session, candidate, now, &valuation, dry);
            skip.insert(candidate.path.clone());
            continue;
        }
        let reason = deleted(config, candidate, now, &valuation);
        match attempt(&session, candidate, paths, &effective, &reason) {
            Attempt::Failed => drop(skip.insert(candidate.path.clone())),
            Attempt::Abort => return,
            Attempt::Deleted | Attempt::Changed => {}
        }
    }
}
