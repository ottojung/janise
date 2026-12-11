use super::{Candidate, Path, PathBuf, Session, directory, eligible, io, move_in, relocate};
use std::fs::File;

pub struct Transfer {
    pub entries: Vec<PathBuf>,
    pub retained: bool,
}

pub fn transfer(session: &Session, candidate: &Candidate, bin: &Path) -> io::Result<Transfer> {
    let original = candidate
        .directory
        .then(|| directory(&candidate.path).ok())
        .flatten();
    match move_in(candidate, bin) {
        Ok(entry) => Ok(Transfer {
            entries: vec![entry],
            retained: false,
        }),
        Err(error) => {
            let original = original.ok_or(error)?;
            let entries = children(session, candidate, &original, bin)?;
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

fn children(
    session: &Session,
    candidate: &Candidate,
    saved: &File,
    bin: &Path,
) -> io::Result<Vec<PathBuf>> {
    let mut protected = session.bins.paths();
    protected.extend(session.items.iter().map(|item| item.path.clone()));
    protected.extend(
        session
            .world
            .mounts(&session.config.root)
            .into_iter()
            .map(|m| m.point),
    );
    let allowed = eligible::mount_children(session, candidate);
    relocate(&candidate.path, saved, bin, &protected, allowed.as_ref())
}
