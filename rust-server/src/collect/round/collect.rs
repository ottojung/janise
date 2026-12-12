use super::act::Interactive;
use super::pool::Pool;
use super::step::{Outcome, step};
use super::{Bins, Config, Dry, Mount, Paths, Run, RunOptions, World};
use std::collections::HashSet;
use std::path::PathBuf;

/// Everything one pool's collection needs across its decisions.
pub struct Ctx<'a> {
    pub world: &'a dyn World,
    pub config: &'a Config,
    pub paths: &'a Paths,
    pub mounts: &'a [Mount],
    pub pool: &'a Pool,
    pub dry: Option<&'a Dry>,
    pub interactive: Option<&'a Interactive>,
    pub options: RunOptions,
    pub skip: HashSet<PathBuf>,
    pub warned: HashSet<PathBuf>,
    pub asked: HashSet<PathBuf>,
}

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
        warned: HashSet::new(),
        asked: HashSet::new(),
    };
    loop {
        match step(&mut ctx, bins) {
            Outcome::Go => {}
            Outcome::PoolDone => return false,
            Outcome::StopWake => return true,
        }
    }
}
