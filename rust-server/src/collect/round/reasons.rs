use super::{Candidate, Config, HashSet, Session, encode};
use std::path::PathBuf;

pub fn forecast(session: &mut Session, candidate: &Candidate) -> String {
    let config = session.config;
    let valuation = session.effective(candidate).describe(session.items);
    format!(
        "Janise may move {} to the bin soon if free space on {} stays low: it is below \
         {} bytes, and Janise starts staging below {} bytes. {valuation}",
        encode(&candidate.path),
        candidate.mount.display(),
        config.space_limit_warning,
        config.space_limit_light,
    )
}

/// Explain a staging or permanent-deletion decision.
pub fn deleted(
    config: &Config,
    candidate: &Candidate,
    (now, permanent): (u64, bool),
    valuation: &str,
) -> String {
    if !permanent {
        return format!(
            "Janise staged {} with {now} real bytes available on {}. {valuation}",
            encode(&candidate.path),
            candidate.mount.display()
        );
    }
    if now > config.space_limit_emergency {
        return format!(
            "Janise deleted {} with operator approval; {now} bytes were available on {}. {valuation}",
            encode(&candidate.path),
            candidate.mount.display()
        );
    }
    format!(
        "Janise deleted {} because only {now} bytes were available on {}, \
         at or below the emergency limit of {} bytes. {valuation}",
        encode(&candidate.path),
        candidate.mount.display(),
        config.space_limit_emergency,
    )
}

/// Warn a directory once per wake-up under light pressure.
pub fn warn_once(session: &mut Session, candidate: &Candidate, warned: &mut HashSet<PathBuf>) {
    if candidate.directory && warned.insert(candidate.path.clone()) {
        let reason = forecast(session, candidate);
        session.warn(candidate, &reason);
    }
}
