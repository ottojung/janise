use std::fs::File;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;

/// Create `file` and fill it with `write`, or leave an existing file as it
/// is. A failed write removes the file it created, so a later call can
/// create it again; failing to remove it is reported with the write error.
pub fn create_once(file: &Path, write: impl FnOnce(&mut File) -> Result<()>) -> Result<()> {
    let mut created = match File::create_new(file) {
        Err(e) if e.kind() == ErrorKind::AlreadyExists => return Ok(()),
        created => created?,
    };
    write(&mut created).map_err(|e| match std::fs::remove_file(file) {
        Ok(()) => e,
        Err(r) => Error::new(
            e.kind(),
            format!("{e}; cannot remove the incomplete file: {r}"),
        ),
    })
}
