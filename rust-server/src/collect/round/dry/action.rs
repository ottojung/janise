use super::{Candidate, Dry, Session, encode};

pub(super) fn report(
    session: &Session,
    candidate: &Candidate,
    now: u64,
    permanent: bool,
    valuation: &str,
    dry: &Dry,
) -> u64 {
    let config = session.config;
    let size = if permanent {
        session.world.size(&candidate.path)
    } else {
        session.world.bin_bytes(&candidate.path)
    };
    let mount = candidate.mount.display();
    let pressure = if permanent && now <= config.space_limit_emergency {
        format!(
            "emergency pressure: {now} bytes are available on {mount}, at or below the emergency limit of {} bytes",
            config.space_limit_emergency
        )
    } else if permanent {
        format!("interactive critical mode: {now} bytes are available on {mount}")
    } else {
        format!("light pressure: {now} real bytes are available on {mount}")
    };
    let path = encode(&candidate.path);
    if permanent {
        dry.would(format!(
            "delete {path} ({size} bytes) on {mount} under {pressure}. {valuation}"
        ));
        dry.free(candidate.pool, size);
        0
    } else {
        dry.would(format!("move {path} to bin ({size} bytes of bin credit; no immediate free space) under {pressure}. {valuation}"));
        size
    }
}
