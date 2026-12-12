use super::{Attempt, Candidate, Ctx, Effective, Outcome, Session, attempt, deleted, dry, space};

pub fn run(
    ctx: &mut Ctx,
    session: &mut Session,
    candidate: &Candidate,
    now: u64,
    whole: bool,
) -> Outcome {
    let effective = if whole {
        Effective {
            registration: candidate.registration,
            valuation: None,
            failure: None,
        }
    } else {
        session.effective(candidate)
    };
    let valuation = if whole {
        "Operator approved the whole parent path. The subpath valuation does not rate its loss or recovery.".to_string()
    } else {
        effective.describe(session.items)
    };
    if let Some(dry) = ctx.dry {
        dry::delete(session, candidate, now, &valuation, dry);
        ctx.skip.insert(candidate.path.clone());
        return next(ctx);
    }
    if ctx.interactive.is_some() {
        session
            .bins
            .prepare_interactive(&ctx.paths.registry(), &candidate.mount, ctx.mounts);
    }
    let reason = deleted(ctx.config, candidate, now, &valuation);
    let result = attempt(session, candidate, ctx.paths, &effective, &reason);
    space::after(ctx, candidate, &result);
    match result {
        Attempt::Failed | Attempt::Contents => drop(ctx.skip.insert(candidate.path.clone())),
        Attempt::Abort => return Outcome::StopWake,
        Attempt::Deleted | Attempt::Changed => {}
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
