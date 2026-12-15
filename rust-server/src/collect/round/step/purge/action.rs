use super::{Ctx, Entry, bin, encode, report};

pub fn purge(ctx: &Ctx, entry: &mut Entry, reason: &str) -> bool {
    if let Some(dry) = ctx.dry {
        if entry.blocked {
            dry.would(format!("retry blocked purge {reason}; no bin credit"));
            return false;
        }
        dry.would(format!("purge {reason}"));
        dry.free(entry.pool, entry.bytes);
        return true;
    }
    match entry.purge(ctx.mounts, &ctx.paths.registry()) {
        Ok(()) => {
            report::purged(ctx, entry, reason);
            true
        }
        Err(e) => {
            entry.blocked = true;
            bin::mark_blocked(&entry.payload, &ctx.paths.registry());
            eprintln!(
                "janise: cannot purge {}: {e}; excluding {} blocked bytes from bin credit",
                encode(&entry.payload),
                entry.bytes
            );
            false
        }
    }
}
