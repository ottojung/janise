use super::{Ctx, Entry, Outcome, prompt};

pub fn approve(ctx: &mut Ctx, entry: &Entry) -> Result<(), Outcome> {
    if ctx.interactive.is_some() {
        use prompt::Choice;
        match prompt::ask(
            &entry.payload,
            entry.receipt.registration.as_deref(),
            None,
            "permanent deletion",
        ) {
            Choice::Stop | Choice::Parent => return Err(Outcome::StopWake),
            Choice::Skip => {
                ctx.skip_bin(entry);
                return Err(Outcome::Go);
            }
            Choice::Yes => {}
        }
    }
    Ok(())
}
