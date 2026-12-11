use super::{Options, Paths, normalize, registry};
use registry::encode;
use std::ffi::OsString;
use std::path::PathBuf;

pub fn unregister(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let path = absolute(Options::parse(args, &["path"])?.require("path")?)?;
    let old = registry::remove(&paths.registry(), &path)?;
    let old = old.ok_or_else(|| format!("{} is not registered", encode(&path)))?;
    registry::store::remove(&old.store)
}

/// Interpret a path argument relative to the working directory.
pub fn absolute(path: &OsString) -> Result<PathBuf, String> {
    let current = std::env::current_dir().map_err(|e| format!("cannot resolve {path:?}: {e}"))?;
    Ok(normalize(&current.join(path)))
}
