use std::{fs, path::PathBuf};
pub(super) fn next(dirs: &mut Vec<fs::ReadDir>) -> Option<PathBuf> {
    loop {
        match dirs.last_mut()?.next() {
            Some(Ok(entry)) => return Some(entry.path()),
            Some(Err(_)) => {}
            None => {
                dirs.pop();
            }
        }
    }
}
