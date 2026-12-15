mod scan;
use super::events::receipt_event;
use super::{BinState, Bins, Event, HashMap, HashSet, Mount, Path, PathBuf, assess, fs, mount_id};

pub fn observe(bins: &mut Bins, mounts: &[Mount]) -> Vec<Event> {
    let (verified, found) = scan::scan(bins, mounts);
    let mut changes = Vec::new();
    let known: HashSet<_> = bins.history.iter().map(|e| e.payload.clone()).collect();
    for event in &mut bins.history {
        if event.ended_at.is_some() {
            continue;
        }
        event.available = found
            .get(&event.payload)
            .is_some_and(|e| e.original == event.original);
        if !event.available
            && verified.iter().any(|bin| event.payload.starts_with(bin))
            && matches!(fs::symlink_metadata(&event.payload), Err(e) if e.kind()==std::io::ErrorKind::NotFound)
        {
            event.finish(false);
            changes.push(event.clone());
        }
    }
    for (payload, event) in found {
        if !known.contains(&payload) {
            bins.history.push(event.clone());
            changes.push(event);
        }
    }
    changes
}
