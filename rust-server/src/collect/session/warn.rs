use super::{Candidate, Session, hooks};

impl Session<'_> {
    /// Warn a candidate's directory, or a file's containing directory,
    /// through its effective registration's script or the default file.
    pub fn warn(&self, candidate: &Candidate, reason: &str) {
        let first = candidate.chain.first();
        let script = first.and_then(|&i| self.items[i].warn_script());
        let root = &self.config.root;
        let directory = match candidate.directory {
            true => candidate.path.as_path(),
            false => candidate.path.parent().unwrap_or(root),
        };
        hooks::warn(directory, script.as_deref(), reason, self.config);
    }
}
