use super::{Config, Item, hooks};

/// Delete the exhausted module and warn at the registered path itself.
pub fn exhausted(item: &Item, config: &Config) -> String {
    let removal = match std::fs::remove_file(item.valuation_module()) {
        Ok(()) => "Janise deleted its stored module".to_string(),
        Err(e) => format!("deleting its stored module failed: {e}"),
    };
    let reason = format!(
        "The valuation registered for {} exceeded the limit of {} executed \
         WebAssembly instructions, so {removal}. Until the path is registered \
         again, it takes the valuation of its registered ancestors.",
        item.path.display(),
        config.valuation_instruction_limit
    );
    let directory = match item.path.is_file() {
        true => item.path.parent().unwrap_or(&config.root),
        false => item.path.as_path(),
    };
    let script = item.warn_script();
    hooks::warn(directory, script.as_deref(), &reason, &config.root);
    reason
}
