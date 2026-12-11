use super::{Candidate, Dry, Session, encode};

/// Report a deletion and count the candidate's apparent size as freed
/// on its filesystem pool.
pub fn delete(session: &Session, candidate: &Candidate, now: u64, valuation: &str, dry: &Dry) {
    let config = session.config;
    let size = session.world.size(&candidate.path);
    dry.free(candidate.pool, size);
    let mount = candidate.mount.display();
    let pressure = match now <= config.space_limit_emergency {
        true => format!(
            "emergency pressure: {now} bytes are available on {mount}, at or below the \
             emergency limit of {} bytes",
            config.space_limit_emergency,
        ),
        false => format!(
            "light pressure: {now} bytes are available on {mount}, below the light \
             limit of {} bytes",
            config.space_limit_light,
        ),
    };
    let path = encode(&candidate.path);
    dry.would(format!(
        "delete {path} ({size} bytes) on {mount} under {pressure}. {valuation}"
    ));
}
