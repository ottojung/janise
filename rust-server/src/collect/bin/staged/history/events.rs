use super::{Event, Path, Receipt, fs, history, io, now, registry, stage};
use rusqlite::Connection;

pub(super) fn receipt_event(payload: &Path) -> Option<Event> {
    let dir = payload.parent()?;
    let receipt = Receipt::read(dir)?;
    let staged_at = fs::metadata(dir.join("receipt.json"))
        .ok()?
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    Some(Event {
        original: receipt.original,
        payload: payload.into(),
        staged_at,
        ended_at: None,
        purged: false,
        blocked: false,
        available: true,
    })
}

pub fn record_stage(db: &Connection, payload: &Path) -> Result<(), String> {
    let mut event = receipt_event(payload).ok_or("cannot read moved item's receipt")?;
    event.staged_at = now();
    history::record(db, &event)
}

pub fn purge(payload: &Path, registry_path: &Path) -> io::Result<()> {
    let event = receipt_event(payload);
    stage::purge(payload)?;
    if let Some(mut event) = event {
        event.finish(true);
        if let Err(e) = registry::exclusively(registry_path, |db| history::record(db, &event)) {
            eprintln!("janise: purge succeeded, but history recording failed: {e}");
        }
    } else {
        eprintln!("janise: purge succeeded but its receipt could not be read for history");
    }
    Ok(())
}
