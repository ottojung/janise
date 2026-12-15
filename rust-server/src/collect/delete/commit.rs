use super::{Attempt, Candidate, Receipt, Session, bin, registry};
use registry::retention;
use std::path::Path;

pub fn move_candidate(
    session: &Session,
    candidate: &Candidate,
    registry_path: &Path,
    bin: &Path,
    receipt: &Receipt,
) -> (Result<Attempt, String>, Option<bin::Transfer>) {
    let mut moved = None;
    let result = registry::exclusively(registry_path, |database| {
        if registry::read(database)? != session.items {
            return Ok(Attempt::Changed);
        }
        let transfer = match bin::transfer(session, candidate, bin, receipt) {
            Ok(transfer) => transfer,
            Err(e) => {
                eprintln!("janise: cannot move {}: {e}", candidate.path.display());
                return Ok(Attempt::Failed);
            }
        };
        let retained = transfer.retained;
        moved = Some(transfer);
        for entry in &moved.as_ref().unwrap().entries {
            bin::record_stage(database, &entry.payload)?;
        }
        if retained {
            return Ok(Attempt::Contents(
                moved
                    .as_ref()
                    .unwrap()
                    .entries
                    .iter()
                    .map(|e| e.original.clone())
                    .collect(),
            ));
        }
        retention::start(database, &candidate.path, retention::now())?;
        Ok(Attempt::Deleted)
    });
    (result, moved)
}
