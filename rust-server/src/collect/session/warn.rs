use super::{Candidate, Session, encode, hooks};

impl Session<'_> {
    /// Warn a candidate's directory, or a file's containing directory,
    /// through its effective registration's script or the default file. A
    /// dry run reports the warning instead.
    pub fn warn(&self, candidate: &Candidate, reason: &str) {
        let script = candidate
            .registration
            .and_then(|i| self.items[i].warn_script());
        let root = &self.config.root;
        let directory = match candidate.directory {
            true => candidate.path.as_path(),
            false => candidate.path.parent().unwrap_or(root),
        };
        match self.dry {
            Some(dry) => dry.would(format!("warn {}: {reason}", encode(directory))),
            None => hooks::warn(directory, script.as_deref(), reason, self.config),
        }
    }
}
