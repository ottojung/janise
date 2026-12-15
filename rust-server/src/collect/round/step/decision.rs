use super::discovery::discovered;
use super::{Bins, Ctx, Mode, Outcome, Session, act, choose, load};

pub fn decide(ctx: &mut Ctx, bins: &mut Bins, available: u64, mode: Mode) -> Outcome {
    let (config, dry) = (ctx.config, ctx.dry);
    let Some(items) = load(ctx.paths, dry) else {
        return Outcome::StopWake;
    };
    let bin_paths = bins.paths();
    let mut candidates = discovered(ctx, bin_paths, &items);
    let mut session = Session::new(ctx.world, config, &items, dry, bins)
        .interactive(ctx.interactive.is_some())
        .restrict(ctx.mounts, &ctx.attempted, &ctx.batches);
    let chosen = choose::choose(ctx, &mut session, &mut candidates, available, mode);
    let Some((choice, now, measured_mode)) = chosen else {
        return Outcome::PoolDone;
    };
    if mode != Mode::Critical && measured_mode == Mode::Critical {
        return Outcome::Go;
    }
    let candidate = candidates[choice].clone();
    act::act(
        ctx,
        &mut session,
        candidate,
        now,
        measured_mode == Mode::Critical,
    )
}
