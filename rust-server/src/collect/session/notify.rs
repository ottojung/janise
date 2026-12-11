use super::{Candidate, Effective, Session, bin, encode, hooks, valuation};
use std::path::PathBuf;

impl Session<'_> {
    fn notify(&self, candidate: &Candidate, effective: &Effective, reason: &str, retained: bool) {
        let script = candidate
            .registration
            .and_then(|i| self.items[i].notify_script());
        hooks::notify(
            &candidate.path,
            candidate.directory,
            script.as_deref(),
            reason,
            self.config,
            retained,
        );
        if let Some(global) = &self.config.notification_script {
            let urgency = valuation::urgency(&effective.valuation());
            hooks::global(global, urgency, &candidate.path, reason, self.config);
        }
    }
    pub fn finish_move(
        &self,
        candidate: &Candidate,
        effective: &Effective,
        reason: &str,
        moved: Vec<PathBuf>,
        retained: bool,
    ) {
        let path = encode(&candidate.path);
        let count = moved.len();
        for entry in moved {
            if let Err(e) = bin::remove(&entry) {
                eprintln!("janise: could not empty the bin for {path}: {e}");
            }
        }
        let text = if retained {
            format!("Janise removed {count} eligible entries from {path} and kept the directory.")
        } else {
            reason.into()
        };
        println!("janise: {text}");
        self.notify(candidate, effective, &text, retained);
    }
}
