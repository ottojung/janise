use super::{Paths, registry};

/// Create an empty registry if absent. Never replace an existing one.
pub fn init(paths: &Paths) -> Result<(), String> {
    let registry = paths.registry();
    std::fs::create_dir_all(&paths.data)
        .map_err(|e| format!("cannot create {}: {e}", paths.data.display()))?;
    let _lock = registry::exclusive(&paths.registry_lock())?;
    match registry.exists() {
        true => println!("{} already exists", registry.display()),
        false => registry::write(&registry, &[])?,
    }
    Ok(())
}
