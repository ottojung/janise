use super::{Candidate, Ctx, Mode, Session, agent, select};

pub fn pick(
    ctx: &mut Ctx,
    session: &mut Session,
    candidates: &mut [Candidate],
    available: u64,
    mode: Mode,
    goal: u64,
) -> Option<usize> {
    let advisor = ctx.options.asks_agent(mode)
        && session.config.agent_script.is_some()
        && !ctx.advisor_failed;
    if let Some(index) = ctx.plan.next(session, candidates, goal, advisor) {
        println!(
            "janise: using revalidated collection plan for {}",
            candidates[index].path.display()
        );
        return Some(index);
    }
    let Some(selection) = select::first(session, candidates, goal) else {
        println!(
            "janise: no eligible candidates remain on {}",
            ctx.pool.rep.display()
        );
        return None;
    };
    if advisor {
        if let Some(mut choices) =
            agent::consult(session, candidates, &selection, available, &ctx.pool.rep)
        {
            let first = choices.remove(0);
            ctx.plan.set(session, candidates, choices, true);
            return Some(first);
        }
        ctx.advisor_failed = true;
    }
    ctx.plan
        .set(session, candidates, selection.following, false);
    Some(selection.first)
}
