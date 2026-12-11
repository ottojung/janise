use super::{Config, Dry, Item, encode, hooks};

/// Delete a failed valuation's stored module and warn at the registered
/// path itself; the registration keeps its hooks and has no valuation. A
/// dry run reports both instead.
pub fn failed(item: &Item, config: &Config, why: &str, dry: Option<&Dry>) -> String {
    let module = item.valuation_module();
    let removed = match dry {
        Some(dry) => {
            dry.remove_module(&module);
            Ok(())
        }
        None => std::fs::remove_file(&module),
    };
    let removal = match removed {
        Ok(()) => "Janise deleted its stored module".to_string(),
        Err(e) => format!("deleting its stored module failed: {e}"),
    };
    let reason = format!(
        "The valuation registered for {} failed: {why}. So {removal}. Until \
         the path is registered again, everything it governs counts as UNKNOWN \
         permanent loss, whatever its ancestors' valuations.",
        encode(&item.path),
    );
    let directory = match item.path.is_file() {
        true => item.path.parent().unwrap_or(&config.root),
        false => item.path.as_path(),
    };
    let script = item.warn_script();
    match dry {
        Some(dry) => {
            let path = encode(&item.path);
            dry.would(format!(
                "delete {}: the valuation of {path} failed: {why}",
                encode(&module)
            ));
            dry.would(format!("warn {}: {reason}", encode(directory)));
        }
        None => hooks::warn(directory, script.as_deref(), &reason, config),
    }
    reason
}
