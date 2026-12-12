use super::{Candidate, Dry, Session, bin, encode};

/// Report a deletion and count the candidate's apparent size as freed
/// on its filesystem pool.
pub fn delete(session: &Session, candidate: &Candidate, now: u64, valuation: &str, dry: &Dry) {
    if let Some(children) = bin::mount_children(session, candidate) {
        let mut children: Vec<_> = children.into_iter().collect();
        children.sort();
        for path in children {
            let item = Candidate {
                path,
                ..candidate.clone()
            };
            report(session, &item, now, valuation, dry);
        }
        return;
    }
    report(session, candidate, now, valuation, dry);
}

fn report(session: &Session, candidate: &Candidate, now: u64, valuation: &str, dry: &Dry) {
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
        false if now < config.space_limit_light => format!(
            "light pressure: {now} bytes are available on {mount}, below the light \
             limit of {} bytes",
            config.space_limit_light,
        ),
        false => format!("interactive critical mode: {now} bytes are available on {mount}"),
    };
    let path = encode(&candidate.path);
    dry.would(format!(
        "delete {path} ({size} bytes) on {mount} under {pressure}. {valuation}"
    ));
}
