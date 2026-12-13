use super::{Ctx, Entry, encode, hooks, measure, valuation};

pub fn purged(ctx: &Ctx, entry: &Entry, reason: &str) {
    let reason = format!("Janise permanently purged {reason}");
    println!("janise: {reason}");
    if let Some(bytes) = measure(ctx.world, entry.pool, &ctx.pool.rep, None) {
        println!(
            "janise: {bytes} bytes are available on {} after deletion",
            encode(&ctx.pool.rep)
        );
    }
    if let Some(script) = &ctx.config.notification_script {
        let urgency = valuation::urgency(&entry.receipt.value);
        hooks::global(
            script,
            urgency,
            &entry.receipt.original,
            &reason,
            ctx.config,
        );
    }
}
