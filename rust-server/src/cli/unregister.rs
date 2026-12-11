use super::{Item, Options, Paths, normalize, registry};
use registry::encode;
use std::ffi::OsString;
use std::path::PathBuf;

pub fn unregister(paths: &Paths, args: &[OsString]) -> Result<(), String> {
    let path = absolute(Options::parse(args, &["path"])?.require("path")?)?;
    let _lock = registry::exclusive(&paths.registry_lock())?;
    let mut items = registry::read(&paths.registry())?;
    let index = items.iter().position(|i| i.path == path);
    let index = index.ok_or_else(|| format!("{} is not registered", encode(&path)))?;
    let old = items.remove(index);
    registry::write(&paths.registry(), &items)?;
    remove_store(&old)
}

pub fn remove_store(item: &Item) -> Result<(), String> {
    let store = &item.store;
    std::fs::remove_dir_all(store)
        .map_err(|e| format!("cannot remove store {}: {e}", store.display()))
}

/// Interpret a path argument relative to the working directory.
pub fn absolute(path: &OsString) -> Result<PathBuf, String> {
    let current = std::env::current_dir().map_err(|e| format!("cannot resolve {path:?}: {e}"))?;
    Ok(normalize(&current.join(path)))
}
