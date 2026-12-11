use super::Item;
use std::path::Path;
use toml::{Table, Value};

/// One `[[item]]` table of the registry file.
pub fn render(item: &Item) -> Value {
    let mut table = Table::new();
    let text = |path: &Path| Value::String(path.to_string_lossy().into_owned());
    table.insert("path".into(), text(&item.path));
    table.insert("store".into(), text(&item.store));
    for (key, set) in [
        ("notification_script", item.notification_script),
        ("warning_script", item.warning_script),
    ] {
        if set {
            table.insert(key.into(), Value::Boolean(true));
        }
    }
    if let Some(metadata) = &item.metadata {
        table.insert("metadata".into(), Value::String(metadata.clone()));
    }
    Value::Table(table)
}
