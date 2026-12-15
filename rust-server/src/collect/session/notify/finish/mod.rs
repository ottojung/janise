mod entries;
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
        let restore = entries::finish(self, candidate, moved, permanent, registry_path);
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
