mod act;
mod choose;
mod collect;
mod dry;
mod forecast;
mod pool;
mod reasons;
mod step;

use super::agent;
use super::bin::Bins;
use super::delete::{Attempt, attempt};
use super::session::{Dry, Session};
use super::{
    Candidate, Config, Item, Mount, Paths, World, bin, discover, encode, load, measure, select,
};
use forecast::warn_once;
use std::collections::HashSet;

/// One wake-up across every reachable filesystem: apply the pressure
/// thresholds to each pool independently. A dry run reports each pool's
/// measured space.
pub fn run(
    world: &dyn World,
    config: &Config,
    paths: &Paths,
    items: &[Item],
    mounts: &[Mount],
    bins: &mut Bins,
    dry: Option<&Dry>,
) {
    for mut pool in pool::groups(mounts) {
        let Some((point, available)) = pool.points.iter().find_map(|point| {
            measure(world, pool.id, point, dry).map(|available| (point.clone(), available))
        }) else {
            continue;
        };
        pool.rep = point;
        if dry.is_some() {
            println!(
                "janise: {available} bytes are available on {}",
                pool.rep.display()
            );
        }
        if available >= config.space_limit_warning || pool.targets.is_empty() {
            continue;
        }
        if match available >= config.space_limit_light {
            true => forecast::predict(world, config, items, mounts, &pool, bins, dry),
            false => collect::collect_pool(world, config, paths, mounts, &pool, bins, dry),
        } {
            return;
        }
    }
}
