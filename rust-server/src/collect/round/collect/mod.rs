mod context;
pub use context::Ctx;

use super::act::Interactive;
use super::pool::Pool;
use super::step::{Outcome, step};
use super::{Bins, Config, Dry, Mount, Paths, Run, RunOptions, World, select};
use std::collections::HashSet;

/// Delete one candidate at a time on `pool` until its available space
/// reaches the light limit. Returns true when the whole wake-up stops:
/// the registry could not be reloaded.
pub fn collect_pool(
    world: &dyn World,
    config: &Config,
    paths: &Paths,
    mounts: &[Mount],
    pool: &Pool,
    bins: &mut Bins,
    run: Run,
) -> bool {
    let mut ctx = Ctx {
        world,
        config,
        paths,
        mounts,
        pool,
        dry: run.dry,
        interactive: run.interactive,
        options: run.options,
        skip: HashSet::new(),
        attempted: HashSet::new(),
        batches: HashSet::new(),
        bin_credit: 0,
        plan: Default::default(),
        advisor_failed: false,
    };
    loop {
        match step(&mut ctx, bins) {
            Outcome::Go => {}
            Outcome::PoolDone => return false,
            Outcome::StopWake => return true,
        }
    }
}
