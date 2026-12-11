use super::{Config, Item, encode, hooks};

/// Delete the exhausted module and warn at the registered path itself.
pub fn exhausted(item: &Item, config: &Config) -> String {
    let removal = match std::fs::remove_file(item.valuation_module()) {
        Ok(()) => "Janise deleted its stored module".to_string(),
        Err(e) => format!("deleting its stored module failed: {e}"),
    };
    let reason = format!(
        "The valuation registered for {} exceeded its limit of {} units of \
         metered WebAssembly work, so {removal}. Until the path is registered \
         again, it takes the valuation of its registered ancestors.",
        encode(&item.path),
        config.valuation_instruction_limit
    );
    let directory = match item.path.is_file() {
        true => item.path.parent().unwrap_or(&config.root),
        false => item.path.as_path(),
    };
    let script = item.warn_script();
    hooks::warn(directory, script.as_deref(), &reason, config);
    reason
}
