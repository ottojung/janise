use super::collect::Ctx;
use super::reasons::deleted;
use super::step::Outcome;
use super::{Attempt, Candidate, Item, Session, attempt};

/// Report or perform the deletion of the chosen candidate.
pub fn act(
    ctx: &mut Ctx,
    session: &mut Session,
    candidate: &Candidate,
    items: &[Item],
    now: u64,
) -> Outcome {
    let effective = session.effective(candidate);
    let valuation = effective.describe(items);
    if let Some(dry) = ctx.dry {
        super::dry::delete(session, candidate, now, &valuation, dry);
        ctx.skip.insert(candidate.path.clone());
        return if ctx.options.one {
            Outcome::StopWake
        } else {
            Outcome::Go
        };
    }
    let reason = deleted(ctx.config, candidate, now, &valuation);
    match attempt(session, candidate, ctx.paths, &effective, &reason) {
        Attempt::Failed | Attempt::Contents => drop(ctx.skip.insert(candidate.path.clone())),
        Attempt::Abort => return Outcome::StopWake,
        Attempt::Deleted | Attempt::Changed => {}
    }
    if ctx.options.one {
        Outcome::StopWake
    } else {
        Outcome::Go
    }
}
