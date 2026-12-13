use super::{
    Candidate, Path, PathBuf, Receipt, Session, directory, eligible, io, move_in, relocate,
};

pub struct Transfer {
    pub entries: Vec<PathBuf>,
    pub retained: bool,
}

pub fn transfer(
    session: &Session,
    candidate: &Candidate,
    bin: &Path,
    receipt: &Receipt,
) -> io::Result<Transfer> {
    let original = candidate
        .directory
        .then(|| directory(&candidate.path).ok())
        .flatten();
    match move_in(candidate, bin, receipt) {
        Ok(entry) => Ok(Transfer {
            entries: vec![entry],
            retained: false,
        }),
        Err(error) => {
            let original = original.ok_or(error)?;
            let entries = relocate(
                &candidate.path,
                &original,
                bin,
                &eligible::protected(session),
                eligible::mount_children(session, candidate).as_ref(),
                receipt,
            )?;
            if entries.is_empty() {
                return Err(io::Error::other(
                    "the directory could not be moved and no eligible child could be moved",
                ));
            }
            Ok(Transfer {
                entries,
                retained: true,
            })
        }
    }
}
