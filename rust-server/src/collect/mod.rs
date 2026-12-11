mod agent;
mod bin;
mod delete;
mod discover;
mod retain;
mod round;
mod select;
mod session;
mod world;

use super::config::{Config, Paths};
use super::hooks::{self, Choice};
use super::registry::{self, Item, encode};
use super::valuation::{self, Loss, Raw, Valuation};
pub use discover::{Candidate, discover};
use retain::load;
use session::Dry;
use world::measure;
pub use world::{Mount, System, World, measure::available};

/// One wake-up: recover recorded bins, apply retention, initialize bins
/// for the reachable mounts, then warn or collect per filesystem.
pub fn wake_up(world: &dyn World, config: &Config, paths: &Paths) {
    wake(world, config, paths, None);
}

/// A dry run of one wake-up: report what Janise would delete and warn,
/// and why, without changing anything.
pub fn dry_run(world: &dyn World, config: &Config, paths: &Paths) {
    wake(world, config, paths, Some(&Dry::default()));
}

fn wake(world: &dyn World, config: &Config, paths: &Paths, dry: Option<&Dry>) {
    let mounts = world.mounts(&config.root);
    if mounts.is_empty() {
        return;
    }
    let mut bins = match bin::Bins::load(&paths.registry()) {
        Ok(bins) => bins,
        Err(e) => return eprintln!("janise: {e}; skipping wake-up"),
    };
    bin::recover(&mut bins, &paths.registry(), &mounts, dry);
    retain::retain(config, paths, dry);
    let Some(items) = load(paths, dry) else {
        return;
    };
    if dry.is_none() {
        bin::initialize(&mut bins, world, config, &items, &paths.registry(), &mounts);
    }
    round::run(world, config, paths, &items, &mounts, &mut bins, dry);
}
