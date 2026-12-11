use super::{Candidate, Dry, Session, encode};

/// Report a deletion and count the candidate's apparent size as freed.
pub fn delete(session: &Session, candidate: &Candidate, now: u64, valuation: &str, dry: &Dry) {
    let config = session.config;
    let size = session.world.size(&candidate.path);
    dry.free(size);
    let pressure = match now <= config.space_limit_emergency {
        true => format!(
            "emergency pressure: {now} bytes are available on {}, at or below the \
             emergency limit of {} bytes",
            config.root.display(),
            config.space_limit_emergency,
        ),
        false => format!(
            "light pressure: {now} bytes are available on {}, below the light \
             limit of {} bytes",
            config.root.display(),
            config.space_limit_light,
        ),
    };
    let path = encode(&candidate.path);
    dry.would(format!(
        "delete {path} ({size} bytes) under {pressure}. {valuation}"
    ));
}
