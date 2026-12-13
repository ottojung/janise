use super::{Candidate, Config, encode};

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
