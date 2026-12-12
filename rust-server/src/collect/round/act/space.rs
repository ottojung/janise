use super::{Attempt, Candidate, Ctx, encode, measure};

pub fn after(ctx: &Ctx, candidate: &Candidate, result: &Attempt) {
    if matches!(result, Attempt::Deleted | Attempt::Contents)
        && let Some(bytes) = measure(ctx.world, candidate.pool, &candidate.mount, None)
    {
        println!(
            "janise: {bytes} bytes are available on {} after deletion",
            encode(&candidate.mount)
        );
    }
}
