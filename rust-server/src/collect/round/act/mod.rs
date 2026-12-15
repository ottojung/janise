mod approved;
mod execute;
mod parent;
pub(super) mod prompt;
mod rating;
mod remember;
mod skipped;
mod space;

use super::collect::Ctx;
use super::reasons::deleted;
use super::step::Outcome;
use super::{
    Attempt, Candidate, Effective, Entry, Item, Session, attempt, bin, discover, dry, encode,
    measure,
};
pub use skipped::{Interactive, retain};

/// Report or perform the selected action, after any requested approval.
pub fn act(
    ctx: &mut Ctx,
    session: &mut Session,
    candidate: Candidate,
    now: u64,
    permanent: bool,
) -> Outcome {
    let (candidate, whole) = if ctx.interactive.is_some() {
        match approved::choose(ctx, session, candidate, permanent) {
            Ok(selection) => selection,
            Err(outcome) => return outcome,
        }
    } else {
        (candidate, false)
    };
    if !session.allowed(&candidate) {
        remember::remember(
            ctx,
            &candidate,
            (candidate.path == candidate.mount).then(Vec::new),
        );
        return Outcome::Go;
    }
    execute::run(ctx, session, &candidate, now, (whole, permanent))
}
