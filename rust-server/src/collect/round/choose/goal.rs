use super::{Bins, Ctx, Mode};

pub fn goal(ctx: &Ctx, bins: &Bins, available: u64, mode: Mode) -> u64 {
    match mode {
        Mode::Critical => ctx
            .config
            .space_limit_emergency
            .saturating_add(1)
            .saturating_sub(available),
        _ => ctx.config.space_limit_light.saturating_sub(
            available
                .saturating_add(bins.staged_bytes(ctx.pool.id))
                .saturating_add(ctx.bin_credit),
        ),
    }
    .max(1)
}
