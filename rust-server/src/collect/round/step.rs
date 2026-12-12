use super::collect::Ctx;
use super::{Bins, Session, discover, load, measure, select};

/// One deletion decision on a pool.
pub enum Outcome {
    Go,
    PoolDone,
    StopWake,
}

pub fn step(ctx: &mut Ctx, bins: &mut Bins) -> Outcome {
    let (config, pool, dry) = (ctx.config, ctx.pool, ctx.dry);
    let below_light = |a: &u64| *a < config.space_limit_light;
    let Some(available) = measure(ctx.world, pool.id, &pool.rep, dry).filter(below_light) else {
        return Outcome::PoolDone;
    };
    let Some(items) = load(ctx.paths, dry) else {
        return Outcome::StopWake;
    };
    let bin_paths = bins.paths();
    let mut session =
        Session::new(ctx.world, config, &items, dry, bins).interactive(ctx.interactive.is_some());
    let mut candidates = discover(
        &config.root,
        ctx.mounts,
        &pool.targets,
        &bin_paths,
        &items,
        &ctx.skip,
    );
    super::act::retain(ctx.interactive, &mut candidates, &items);
    let Some(first) = select::first(&mut session, &mut candidates) else {
        println!(
            "janise: no eligible candidates remain on {}",
            pool.rep.display()
        );
        return Outcome::PoolDone;
    };
    let chosen = super::choose::choose(
        &mut session,
        &mut candidates,
        first,
        available,
        pool,
        (&mut ctx.warned, &mut ctx.asked),
        ctx.options,
    );
    let Some((choice, now)) = chosen else {
        return Outcome::PoolDone;
    };
    let candidate = candidates[choice].clone();
    super::act::act(ctx, &mut session, candidate, now)
}
