use super::Item;
use super::render::render;
use std::path::{Path, PathBuf};
use toml::{Table, Value};

pub fn read(path: &Path) -> Result<Vec<Item>, String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read registry {}: {e}", path.display()))?;
    parse(&text).map_err(|e| format!("invalid registry {}: {e}", path.display()))
}

fn parse(text: &str) -> Result<Vec<Item>, String> {
    let table: Table = text.parse().map_err(|e| format!("{e}"))?;
    match table.get("item") {
        None => Ok(Vec::new()),
        Some(Value::Array(items)) => items.iter().map(item).collect(),
        Some(_) => Err("item must be an array of tables".into()),
    }
}

fn item(value: &Value) -> Result<Item, String> {
    let table = value.as_table().ok_or("item must be a table")?;
    let text = |key: &str| table.get(key).and_then(Value::as_str);
    let flag = |key: &str| table.get(key).and_then(Value::as_bool).unwrap_or(false);
    Ok(Item {
        path: PathBuf::from(text("path").ok_or("item without path")?),
        store: PathBuf::from(text("store").ok_or("item without store")?),
        notification_script: flag("notification_script"),
        warning_script: flag("warning_script"),
        metadata: text("metadata").map(String::from),
    })
}

/// Replace the registry atomically. Callers hold the registry lock.
pub fn write(path: &Path, items: &[Item]) -> Result<(), String> {
    let mut table = Table::new();
    if !items.is_empty() {
        table.insert(
            "item".into(),
            Value::Array(items.iter().map(render).collect()),
        );
    }
    let temporary = path.with_extension("toml.new");
    std::fs::write(&temporary, table.to_string())
        .and_then(|()| std::fs::rename(&temporary, path))
        .map_err(|e| format!("cannot write registry {}: {e}", path.display()))
}
