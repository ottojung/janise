use super::{Candidate, Ctx, HashSet, Item, act, discover};
use std::path::PathBuf;

pub fn discovered(ctx: &Ctx, bin_paths: HashSet<PathBuf>, items: &[Item]) -> Vec<Candidate> {
    let mut candidates = discover(
        &ctx.config.root,
        ctx.mounts,
        &ctx.pool.targets,
        &bin_paths,
        items,
        &ctx.skip,
    );
    act::retain(ctx.interactive, &mut candidates, items);
    candidates
}
