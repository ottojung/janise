mod finish;

use super::{Candidate, Effective, Session, bin, encode, hooks, valuation};

impl Session<'_> {
    pub(super) fn notify(
        &self,
        candidate: &Candidate,
        effective: &Effective,
        reason: &str,
        retained: bool,
    ) {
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
}
