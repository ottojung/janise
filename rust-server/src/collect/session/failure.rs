use super::{Dry, Item, encode};

/// Drop a failed valuation's stored module without discarding its registration.
pub fn failed(item: &Item, why: &str, dry: Option<&Dry>, interactive: bool) -> String {
    let module = item.valuation_module();
    let path = encode(&item.path);
    let removal = if interactive {
        "Janise kept its stored module in interactive mode".into()
    } else if let Some(dry) = dry {
        dry.remove_module(&module);
        dry.would(format!(
            "delete {}: the valuation of {path} failed: {why}",
            encode(&module)
        ));
        "Janise would delete its stored module".into()
    } else {
        match std::fs::remove_file(&module) {
            Ok(()) => "Janise deleted its stored module".into(),
            Err(e) => format!("deleting its stored module failed: {e}"),
        }
    };
    let until = match interactive {
        true => "For this decision",
        false => "Until the path is registered again",
    };
    format!(
        "The valuation registered for {path} failed: {why}. {removal}. {until},          everything it governs counts as UNKNOWN permanent loss, whatever its ancestors' valuations."
    )
}
