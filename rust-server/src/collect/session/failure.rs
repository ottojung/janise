use super::{Config, Dry, Item, encode, hooks};

/// Delete a failed valuation's stored module and warn at the registered
/// path itself; the registration keeps its hooks and has no valuation. A
/// dry run reports both instead.
pub fn failed(
    item: &Item,
    config: &Config,
    why: &str,
    dry: Option<&Dry>,
    interactive: bool,
) -> String {
    let module = item.valuation_module();
    let removed = match (dry, interactive) {
        (_, true) => Ok(()),
        (Some(dry), false) => {
            dry.remove_module(&module);
            Ok(())
        }
        (None, false) => std::fs::remove_file(&module),
    };
    let removal = match removed {
        Ok(()) if interactive => "Janise kept its stored module in interactive mode".to_string(),
        Ok(()) => "Janise deleted its stored module".to_string(),
        Err(e) => format!("deleting its stored module failed: {e}"),
    };
    let until = match interactive {
        true => "For this decision",
        false => "Until the path is registered again",
    };
    let path = encode(&item.path);
    let reason = format!(
        "The valuation registered for {path} failed: {why}. {removal}. {until}, \
         everything it governs counts as UNKNOWN \
         permanent loss, whatever its ancestors' valuations."
    );
    let directory = match item.path.is_file() {
        true => item.path.parent().unwrap_or(&config.root),
        false => item.path.as_path(),
    };
    match dry {
        Some(dry) => {
            if !interactive {
                dry.would(format!(
                    "delete {}: the valuation of {path} failed: {why}",
                    encode(&module)
                ));
            }
            dry.would(format!("warn {}: {reason}", encode(directory)));
        }
        None => hooks::warn(directory, item.warn_script().as_deref(), &reason, config),
    }
    reason
}
