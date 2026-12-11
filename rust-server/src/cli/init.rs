use super::{Paths, registry};

/// Create an empty registry if absent. Never replace an existing one.
pub fn init(paths: &Paths) -> Result<(), String> {
    let registry = paths.registry();
    std::fs::create_dir_all(&paths.data)
        .map_err(|e| format!("cannot create {}: {e}", paths.data.display()))?;
    if !registry::create(&registry)? {
        println!("{} already exists", registry.display());
    }
    Ok(())
}
