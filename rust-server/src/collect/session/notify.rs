use super::{Candidate, Effective, Session, hooks, valuation};

impl Session<'_> {
    /// Tell the deleted candidate's registration and the global script.
    pub fn notify(&self, candidate: &Candidate, effective: &Effective, reason: &str) {
        let (root, path) = (&self.config.root, candidate.path.as_path());
        let first = candidate.chain.first();
        let script = first.and_then(|&i| self.items[i].notify_script());
        hooks::notify(path, candidate.directory, script.as_deref(), reason, root);
        if let Some(global) = &self.config.notification_script {
            let urgency = valuation::urgency(effective.source.as_ref().map(|(_, v)| v));
            hooks::global(global, urgency, path, reason, root);
        }
    }
}
