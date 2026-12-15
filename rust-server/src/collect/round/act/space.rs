use super::{Attempt, Candidate, Ctx, Session, encode, measure};

pub fn after(
    ctx: &Ctx,
    session: &Session,
    candidate: &Candidate,
    result: &Attempt,
    permanent: bool,
) {
    if matches!(result, Attempt::Deleted | Attempt::Contents(_))
        && let Some(bytes) = measure(ctx.world, candidate.pool, &candidate.mount, None)
    {
        let held = session.bins.staged_bytes(candidate.pool);
        let effective = bytes.saturating_add(held);
        let action = if permanent {
            "deletion"
        } else {
            "moving to bin"
        };
        println!(
            "janise: {bytes} bytes are available on {} after {action}; {effective} effective bytes including {held} in the bin",
            encode(&candidate.mount)
        );
    }
}

pub fn skip_failed_purges(ctx: &mut Ctx, session: &Session, before: usize, permanent: bool) {
    if permanent {
        ctx.skip.extend(
            session.bins.staged[before..]
                .iter()
                .map(|e| e.payload.clone()),
        );
    }
}
