use super::{Candidate, Ctx, Outcome, Session, parent, prompt};
use std::{os::unix::fs::MetadataExt, path::Path};

fn identity(path: &Path) -> Option<(u64, u64, u32)> {
    let m = std::fs::symlink_metadata(path).ok()?;
    Some((m.dev(), m.ino(), m.mode()))
}

pub fn choose(
    ctx: &mut Ctx,
    session: &Session,
    candidate: Candidate,
    permanent: bool,
) -> Result<(Candidate, bool), Outcome> {
    let item = candidate.registration.map(|i| &session.items[i]);
    let parent = parent::candidate(ctx, session, &candidate);
    let original = identity(&candidate.path);
    let parent_id = parent.as_ref().and_then(|p| identity(&p.path));
    let choice = prompt::ask(
        &candidate.path,
        item.map(|i| i.path.as_path()),
        parent.as_ref().map(|p| p.path.as_path()),
        if permanent {
            "deletion"
        } else {
            "moving to the bin"
        },
    );
    let (mut chosen, expected, whole) = match choice {
        prompt::Choice::Stop => return Err(Outcome::StopWake),
        prompt::Choice::Skip => {
            if let (Some(interactive), Some(item)) = (ctx.interactive, item) {
                interactive.skip(item);
            } else {
                ctx.skip.insert(candidate.path);
            }
            return Err(Outcome::Go);
        }
        prompt::Choice::Yes => (candidate, original, false),
        prompt::Choice::Parent => (parent.ok_or(Outcome::StopWake)?, parent_id, true),
    };
    if expected.is_none()
        || identity(&chosen.path) != expected
        || session.world.mounts(&ctx.config.root) != ctx.mounts
    {
        eprintln!("janise: the target or mounts changed while awaiting approval; stopped");
        return Err(Outcome::StopWake);
    }
    chosen.proposed = true;
    Ok((chosen, whole))
}
