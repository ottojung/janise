use super::{Candidate, Effective, NOTICE_FILE, rank};

/// Whether a candidate is eligible at all: not infinitely valued.
pub fn eligible(effective: &Effective) -> bool {
    rank::rank(effective).is_some()
}

/// A directory holding only its own deletion notice is already cleared.
pub fn cleared(candidate: &Candidate) -> bool {
    if !candidate.directory {
        return false;
    }
    let Ok(entries) = std::fs::read_dir(&candidate.path) else {
        return false;
    };
    let names: Vec<_> = entries.take(2).flatten().map(|e| e.file_name()).collect();
    names.len() == 1 && names[0] == NOTICE_FILE
}
