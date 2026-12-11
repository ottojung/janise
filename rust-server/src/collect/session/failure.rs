use super::{Config, Item, encode, hooks};

/// Delete a failed valuation's stored module and warn at the registered
/// path itself; the registration keeps its hooks but no longer values.
pub fn failed(item: &Item, config: &Config, why: &str) -> String {
    let removal = match std::fs::remove_file(item.valuation_module()) {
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
    hooks::warn(directory, script.as_deref(), &reason, config);
    reason
}
