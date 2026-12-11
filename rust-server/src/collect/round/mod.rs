mod forecast;

use super::delete::{Attempt, attempt};
use super::session::Session;
use super::{Candidate, Config, Item, Paths, World, agent, discover, load, measure, select};
pub use forecast::predict;
use forecast::warn_once;
use std::collections::HashSet;

/// Delete one candidate at a time until available space reaches the light limit.
pub fn collect(world: &dyn World, config: &Config, paths: &Paths) {
    let (mut failed, mut warned) = (HashSet::new(), HashSet::new());
    let below_light = |a: &u64| *a < config.space_limit_light;
    while let Some(available) = measure(world, config).filter(below_light) {
        let Some(items) = load(paths) else { return };
        let mut session = Session::new(world, config, &items);
        let candidates = discover(&config.root, &config.bin, &items, &failed);
        let Some(first) = select::first(&mut session, &candidates) else {
            return println!("janise: no eligible candidates remain");
        };
        let mut choice = first;
        if available > config.space_limit_emergency {
            warn_once(&mut session, &candidates[first], available, &mut warned);
            let agent = agent::consult(&mut session, &candidates, first, available);
            let Some(chosen) = agent else {
                return println!("janise: the agent abstained");
            };
            choice = chosen;
        }
        let Some(now) = measure(world, config).filter(below_light) else {
            return;
        };
        match now <= config.space_limit_emergency {
            true => choice = first,
            false => warn_once(&mut session, &candidates[choice], now, &mut warned),
        }
        let candidate = &candidates[choice];
        let effective = session.effective(candidate);
        let reason = format!(
            "Janise deleted {} because only {now} bytes were available on {}, \
             below the light limit of {} bytes. {}",
            candidate.path.display(),
            config.root.display(),
            config.space_limit_light,
            effective.describe(&items)
        );
        match attempt(&session, candidate, paths, &effective, &reason) {
            Attempt::Failed => drop(failed.insert(candidate.path.clone())),
            Attempt::Abort => return,
            Attempt::Deleted | Attempt::Changed => {}
        }
    }
}
