use std::ffi::OsStr;
use std::hash::{BuildHasher, RandomState};
use std::path::{Path, PathBuf};

/// Create a fresh store directory, never reusing an existing one.
pub fn create(store: &Path) -> Result<PathBuf, String> {
    std::fs::create_dir_all(store)
        .map_err(|e| format!("cannot create {}: {e}", store.display()))?;
    loop {
        let directory = store.join(format!("{:010}", random() % 10_000_000_000));
        match std::fs::create_dir(&directory) {
            Ok(()) => return Ok(directory),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("cannot create {}: {e}", directory.display())),
        }
    }
}

/// Copy an operator's file into a store under a fixed name.
pub fn copy(original: &Path, directory: &Path, name: &str) -> Result<(), String> {
    std::fs::copy(original, directory.join(name))
        .map(|_| ())
        .map_err(|e| format!("cannot copy {}: {e}", original.display()))
}

/// Copy each given operator file into a store under its fixed name.
pub fn copy_all(directory: &Path, files: &[(Option<&OsStr>, &str)]) -> Result<(), String> {
    for (original, name) in files {
        if let Some(original) = original {
            copy(Path::new(original), directory, name)?;
        }
    }
    Ok(())
}

/// Remove a store directory and everything in it. A missing store is
/// already gone.
pub fn remove(store: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(store) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(format!("cannot remove store {}: {e}", store.display()))
        }
        _ => Ok(()),
    }
}

pub fn random() -> u64 {
    RandomState::new().hash_one(std::time::SystemTime::now())
}
