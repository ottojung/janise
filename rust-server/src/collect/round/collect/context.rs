use super::{Config, Dry, HashSet, Interactive, Mount, Paths, Pool, RunOptions, World};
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
    pub bin_credit: u64,
    pub asked: HashSet<PathBuf>,
}
