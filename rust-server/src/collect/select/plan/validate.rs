use super::{Candidate, Hint, Session, Valuation, cleared, estimate};

pub enum Checked {
    Ready(usize),
    Gone,
    Changed,
}

pub fn check(
    hint: &Hint,
    session: &mut Session,
    candidates: &mut [Candidate],
    goal: u64,
    advisor: bool,
) -> Checked {
    let Some(index) = candidates
        .iter()
        .enumerate()
        .filter(|(_, c)| hint.path.starts_with(&c.path))
        .max_by_key(|(_, c)| c.path.components().count())
        .map(|(i, _)| i)
    else {
        return Checked::Gone;
    };
    let region = &candidates[index];
    if region.registration.map(|i| &session.items[i].store) != hint.store.as_ref() {
        return Checked::Changed;
    }
    let Some(target) = session.target(region) else {
        return Checked::Gone;
    };
    if target.path != hint.path {
        return Checked::Changed;
    }
    let value = session.effective(&target).valuation();
    if value != hint.value || matches!(value, Valuation::Infinite { .. }) {
        return Checked::Changed;
    }
    if cleared(session, &target) {
        return Checked::Gone;
    }
    if !advisor && estimate::estimate(session, &target, goal, 2048).0 < goal.div_ceil(8).max(1) {
        return Checked::Changed;
    }
    candidates[index] = target;
    Checked::Ready(index)
}
