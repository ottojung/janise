use super::{Attempt, Candidate, Ctx, Outcome, Session, attempt, deleted, dry, rating, space};

pub fn run(
    ctx: &mut Ctx,
    session: &mut Session,
    candidate: &Candidate,
    now: u64,
    (whole, permanent): (bool, bool),
) -> Outcome {
    let (effective, valuation) = rating::get(session, candidate, whole);
    if let Some(dry) = ctx.dry {
        let staged = dry::action(session, candidate, (now, permanent), &valuation, dry);
        ctx.bin_credit = ctx.bin_credit.saturating_add(staged);
        ctx.attempted.insert(candidate.path.clone());
        return next(ctx);
    }
    if ctx.interactive.is_some() {
        session
            .bins
            .prepare_interactive(&ctx.paths.registry(), &candidate.mount, ctx.mounts);
    }
    let reason = deleted(ctx.config, candidate, (now, permanent), &valuation);
    let before = session.bins.staged.len();
    let result = attempt(
        session,
        candidate,
        ctx.paths,
        &effective,
        (&reason, permanent),
    );
    space::after(ctx, session, candidate, &result, permanent);
    space::skip_failed_purges(ctx, session, before, permanent);
    match result {
        Attempt::Failed | Attempt::Contents | Attempt::Deleted => {
            ctx.attempted.insert(candidate.path.clone());
        }
        Attempt::Abort => return Outcome::StopWake,
        Attempt::Changed => ctx.plan.clear(),
    }
    next(ctx)
}

fn next(ctx: &Ctx) -> Outcome {
    if ctx.options.one {
        Outcome::StopWake
    } else {
        Outcome::Go
    }
}
