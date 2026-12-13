use super::{Candidate, Effective, Session};

pub fn get(session: &mut Session, candidate: &Candidate, whole: bool) -> (Effective, String) {
    let effective = if whole {
        Effective {
            registration: candidate.registration,
            valuation: None,
            failure: None,
        }
    } else {
        session.effective(candidate)
    };
    let valuation = if whole {
        "Operator approved the whole parent path. The subpath valuation does not rate its loss or recovery.".to_string()
    } else {
        effective.describe(session.items)
    };
    (effective, valuation)
}
