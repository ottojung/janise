use super::{Candidate, Effective, Session, bin, encode};
use std::path::Path;

impl Session<'_> {
    pub fn finish_move(
        &mut self,
        candidate: &Candidate,
        effective: &Effective,
        reason: &str,
        moved: &bin::Transfer,
        (permanent, registry_path): (bool, &Path),
    ) {
        let mut restore = Vec::new();
        for payload in &moved.entries {
            if permanent {
                match bin::purge(payload, registry_path) {
                    Ok(()) => continue,
                    Err(e) => eprintln!("janise: could not purge {}: {e}", encode(payload)),
                }
            }
            if let Some(entry) = bin::lookup(payload, candidate.pool, self.world) {
                restore.push(format!(
                    "{} → {}",
                    encode(payload),
                    encode(&entry.receipt.original)
                ));
                self.bins.staged.push(entry);
            }
        }
        let text = if !restore.is_empty() {
            format!(
                "Moved to bin, not permanently deleted. To restore, move each item back if its original path is free (a directory containing only the Janise notice can be moved aside). While binned, an emergency may purge it.\nKeep valuations honest: artificially raising this item’s value can delay a recoverable move until the disk reaches emergency pressure, when Janise may delete it permanently.\n{}\n{reason}",
                restore.join("\n")
            )
        } else if moved.retained {
            format!(
                "Janise removed {} eligible entries from {} and kept the directory.",
                moved.entries.len(),
                encode(&candidate.path)
            )
        } else {
            reason.into()
        };
        println!("janise: {text}");
        self.notify(candidate, effective, &text, moved.retained);
    }
}
