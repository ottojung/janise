use std::path::PathBuf;
use toml::{Table, Value};

pub fn string<'a>(table: &'a Table, key: &str) -> Result<&'a str, String> {
    match table.get(key) {
        Some(Value::String(text)) => Ok(text),
        Some(_) => Err(format!("{key} must be a string")),
        None => Err(format!("{key} is missing")),
    }
}

pub fn integer(table: &Table, key: &str) -> Result<u64, String> {
    match table.get(key) {
        Some(Value::Integer(n)) if *n > 0 => Ok(*n as u64),
        Some(_) => Err(format!("{key} must be a positive integer")),
        None => Err(format!("{key} is missing")),
    }
}

pub fn path(table: &Table, key: &str) -> Result<PathBuf, String> {
    let path = super::normalize(&PathBuf::from(string(table, key)?));
    match path.is_absolute() {
        true => Ok(path),
        false => Err(format!("{key} must be an absolute path")),
    }
}

pub fn optional_path(table: &Table, key: &str) -> Result<Option<PathBuf>, String> {
    match table.contains_key(key) {
        true => path(table, key).map(Some),
        false => Ok(None),
    }
}
