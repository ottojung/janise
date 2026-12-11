mod agent;
mod bin;
mod delete;
mod discover;
mod round;
mod select;
mod session;
mod world;

use super::config::{Config, Paths};
use super::hooks::{self, Choice, NOTICE_FILE};
use super::registry::{self, Item, encode};
use super::valuation::{self, Loss, Raw, Valuation};
pub use discover::{Candidate, discover};
pub use world::{System, World};

/// One wake-up: clean the bin, measure, then warn or collect as pressure requires.
pub fn wake_up(world: &dyn World, config: &Config, paths: &Paths) {
    if let Err(e) = bin::clean(&config.bin) {
        eprintln!("janise: cannot prepare bin {}: {e}", config.bin.display());
    }
    let Some(available) = measure(world, config) else {
        return;
    };
    if available >= config.space_limit_warning {
        return;
    }
    let Some(items) = load(paths) else {
        return;
    };
    match available >= config.space_limit_light {
        true => round::predict(world, config, &items, available),
        false => round::collect(world, config, paths),
    }
}

fn measure(world: &dyn World, config: &Config) -> Option<u64> {
    let available = world.available(&config.root);
    available
        .map_err(|e| eprintln!("janise: cannot measure {}: {e}", config.root.display()))
        .ok()
}

fn load(paths: &Paths) -> Option<Vec<Item>> {
    registry::read(&paths.registry())
        .map_err(|e| eprintln!("janise: {e}; skipping collection"))
        .ok()
}
