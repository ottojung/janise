use super::{Bins, Config, Item, Mode, Mount, Paths, Run, World, collect, forecast, measure, pool};

/// One wake-up across every reachable filesystem: apply the pressure
/// thresholds to each pool independently. A dry run reports each pool's
/// measured space.
pub fn run(
    world: &dyn World,
    config: &Config,
    paths: &Paths,
    items: &[Item],
    mounts: &[Mount],
    bins: &mut Bins,
    run: Run,
) {
    let dry = run.dry;
    for mut pool in pool::groups(mounts) {
        let Some((point, available)) = pool.points.iter().find_map(|point| {
            measure(world, pool.id, point, dry).map(|available| (point.clone(), available))
        }) else {
            continue;
        };
        pool.rep = point;
        if dry.is_some() {
            println!(
                "janise: {available} bytes are available on {}",
                pool.rep.display()
            );
        }
        if run.options.mode_at(available, available, config).is_none() {
            continue;
        }
        bins.scan_pool(pool.id, mounts, world);
        let held = bins.staged_bytes(pool.id);
        let effective = available.saturating_add(held);
        if held > 0 {
            println!(
                "janise: {available} real available bytes on {}; {effective} effective bytes including {held} in the bin",
                pool.rep.display()
            );
        }
        let Some(mode) = run.options.mode_at(available, effective, config) else {
            continue;
        };
        if pool.targets.is_empty() {
            continue;
        }
        if match mode {
            Mode::Warning => forecast::predict(world, config, items, mounts, &pool, bins, run),
            _ => collect::collect_pool(world, config, paths, mounts, &pool, bins, run),
        } {
            return;
        }
    }
}
