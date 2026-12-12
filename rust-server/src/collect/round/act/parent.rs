use super::{Candidate, Ctx, Session, bin, discover};

/// Use the ordinary whole-region boundaries, not the narrower subpath rating.
pub fn candidate(ctx: &Ctx, session: &Session, child: &Candidate) -> Option<Candidate> {
    let scope = &session.items[child.registration?].path;
    if !child.proposed || !child.path.starts_with(scope) || scope == &child.path {
        return None;
    }
    if scope == &child.mount {
        let whole = Candidate {
            path: scope.clone(),
            directory: true,
            ..child.clone()
        };
        return bin::mount_children(session, &whole)
            .filter(|children| !children.is_empty())
            .map(|_| whole);
    }
    discover(
        &ctx.config.root,
        ctx.mounts,
        &ctx.pool.targets,
        &session.bins.paths(),
        session.items,
        &ctx.skip,
    )
    .into_iter()
    .find(|region| {
        region.path == *scope && region.registration == child.registration && region.directory
    })
}
