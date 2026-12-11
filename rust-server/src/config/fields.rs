use serde_json::{Map, Value};
use std::path::PathBuf;

type Table = Map<String, Value>;

fn get<'a>(table: &'a Table, key: &str) -> Result<&'a Value, String> {
    table.get(key).ok_or_else(|| format!("{key} is missing"))
}

pub fn string<'a>(table: &'a Table, key: &str) -> Result<&'a str, String> {
    let value = get(table, key)?;
    value
        .as_str()
        .ok_or_else(|| format!("{key} must be a string"))
}

pub fn integer(table: &Table, key: &str) -> Result<u64, String> {
    let value = get(table, key)?.as_u64().filter(|n| *n > 0);
    value.ok_or_else(|| format!("{key} must be a positive integer"))
}

pub fn path(table: &Table, key: &str) -> Result<PathBuf, String> {
    let path = super::normalize(&PathBuf::from(string(table, key)?));
    match path.is_absolute() {
        true => Ok(path),
        false => Err(format!("{key} must be an absolute path")),
    }
}

/// An absolute path, or null for none.
pub fn path_or_null(table: &Table, key: &str) -> Result<Option<PathBuf>, String> {
    match get(table, key)? {
        Value::Null => Ok(None),
        _ => path(table, key).map(Some),
    }
}
