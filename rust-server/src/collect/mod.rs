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
use session::Dry;
use world::measure;
pub use world::{System, World};

/// One wake-up: clean the bin, apply retention, measure, then warn or
/// collect as pressure requires.
pub fn wake_up(world: &dyn World, config: &Config, paths: &Paths) {
    wake(world, config, paths, None);
}

/// A dry run of one wake-up: report what Janise would delete and warn,
/// and why, without changing anything.
pub fn dry_run(world: &dyn World, config: &Config, paths: &Paths) {
    wake(world, config, paths, Some(&Dry::default()));
}

fn wake(world: &dyn World, config: &Config, paths: &Paths, dry: Option<&Dry>) {
    bin::prepare(&config.bin, dry);
    retain::retain(config, paths, dry);
    let Some(available) = measure(world, config, dry) else {
        return;
    };
    if dry.is_some() {
        let root = config.root.display();
        println!("janise: {available} bytes are available on {root}");
    }
    if available >= config.space_limit_warning {
        return;
    }
    let Some(items) = load(paths) else {
        return;
    };
    match available >= config.space_limit_light {
        true => round::predict(world, config, &items, dry),
        false => round::collect(world, config, paths, dry),
    }
}

fn load(paths: &Paths) -> Option<Vec<Item>> {
    registry::load(&paths.registry())
        .map_err(|e| eprintln!("janise: {e}; skipping collection"))
        .ok()
}
