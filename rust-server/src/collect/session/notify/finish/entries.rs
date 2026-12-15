use super::{Candidate, Path, Session, bin, encode};

pub(super) fn finish(
    session: &mut Session,
    candidate: &Candidate,
    moved: &bin::Transfer,
    permanent: bool,
    registry_path: &Path,
) -> Vec<String> {
    let mut restore = Vec::new();
    for entry in &moved.entries {
        let payload = &entry.payload;
        if permanent {
            match bin::purge(payload, registry_path) {
                Ok(()) => continue,
                Err(e) => eprintln!("janise: could not purge {}: {e}", encode(payload)),
            }
        }
        if let Some(mut entry) = bin::lookup(payload, candidate.pool, session.world) {
            entry.blocked = permanent;
            if permanent {
                bin::mark_blocked(payload, registry_path);
            }
            restore.push(format!(
                "{} → {}",
                encode(payload),
                encode(&entry.receipt.original)
            ));
            session.bins.staged.push(entry);
        }
    }
    restore
}
