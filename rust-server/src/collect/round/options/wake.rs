use super::{
    Bins, Config, Dry, Interactive, Paths, Run, RunOptions, World, initialize, load, recover,
    retain, round,
};

pub fn wake_up(world: &dyn World, config: &Config, paths: &Paths) {
    run_wake(world, config, paths, RunOptions::default());
}

pub fn dry_run(world: &dyn World, config: &Config, paths: &Paths) {
    run_wake(
        world,
        config,
        paths,
        RunOptions {
            dry: true,
            ..RunOptions::default()
        },
    );
}

pub fn run_wake(world: &dyn World, config: &Config, paths: &Paths, options: RunOptions) {
    let dry = options.dry.then(Dry::default);
    let interactive = options.interactive.then(Interactive::default);
    let run = Run {
        interactive: interactive.as_ref(),
        dry: dry.as_ref(),
        options,
    };
    let mounts = world.mounts(&config.root);
    if mounts.is_empty() {
        return;
    }
    let mut bins = match Bins::load(&paths.registry()) {
        Ok(bins) => bins,
        Err(e) => return eprintln!("janise: {e}; skipping wake-up"),
    };
    let cleanup = !options.one && run.interactive.is_none();
    bins.reconcile_history(&paths.registry(), &mounts, run.dry.is_none() && cleanup);
    recover(&mut bins, &paths.registry(), &mounts, run.dry, cleanup);
    if cleanup {
        retain(config, paths, run.dry);
    }
    let Some(items) = load(paths, run.dry) else {
        return;
    };
    if run.dry.is_none() && run.interactive.is_none() {
        initialize(&mut bins, world, config, &items, &paths.registry(), &mounts);
    }
    round(world, config, paths, &mounts, &mut bins, run);
}
