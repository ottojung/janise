use super::{Candidate, Ctx};
use std::path::PathBuf;

pub fn remember(ctx: &mut Ctx, candidate: &Candidate, children: Option<Vec<PathBuf>>) {
    if let Some(children) = children {
        ctx.batches.insert(candidate.path.clone());
        ctx.attempted.extend(children);
    } else {
        ctx.attempted.insert(candidate.path.clone());
    }
}
