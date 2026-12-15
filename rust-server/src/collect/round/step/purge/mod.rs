mod action;
mod approval;
mod order;
mod report;

use super::{Bins, Ctx, Entry, Outcome, Valuation, bin, encode, hooks, measure, prompt, valuation};

pub fn next(ctx: &mut Ctx, bins: &mut Bins) -> Option<Outcome> {
    let index = bins
        .staged
        .iter()
        .enumerate()
        .filter(|(_, e)| e.pool == ctx.pool.id)
        .filter(|(_, e)| !ctx.skip.contains(&e.payload) && !ctx.bin_skipped(e))
        .min_by(|(_, a), (_, b)| {
            order::rank(a)
                .cmp(&order::rank(b))
                .then_with(|| a.receipt.original.cmp(&b.receipt.original))
                .then_with(|| a.payload.cmp(&b.payload))
        })?
        .0;
    let entry = &mut bins.staged[index];
    let path = encode(&entry.payload);
    if let Err(outcome) = approval::approve(ctx, entry) {
        return Some(outcome);
    }
    let reason = format!(
        "{path} (binned from {}): {}",
        encode(&entry.receipt.original),
        entry.receipt.describe()
    );
    if !action::purge(ctx, entry, &reason) {
        ctx.skip.insert(entry.payload.clone());
        return Some(Outcome::Go);
    }
    bins.staged.remove(index);
    Some(if ctx.options.one {
        Outcome::StopWake
    } else {
        Outcome::Go
    })
}
