use super::{Path, events::receipt_event, history, registry};

pub fn mark_blocked(payload: &Path, registry_path: &Path) {
    if let Some(mut event) = receipt_event(payload) {
        event.blocked = true;
        if let Err(e) = registry::exclusively(registry_path, |db| history::record(db, &event)) {
            eprintln!("janise: cannot persist blocked bin status: {e}");
        }
    }
}
