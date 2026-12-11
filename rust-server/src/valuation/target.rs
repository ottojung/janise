use serde_json::Value;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

/// The deletion scope requested by a successful valuation.
/// A rejected proposal is not a failed valuation and cannot make its parent eligible.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Whole,
    Below(PathBuf),
    Invalid,
}

pub fn parse(field: Option<&Value>) -> Target {
    match field {
        None => Target::Whole,
        Some(Value::String(text)) if text == "." => Target::Whole,
        Some(Value::String(text)) => match super::decode(text) {
            Ok(path)
                if path
                    .as_os_str()
                    .as_bytes()
                    .split(|&b| b == b'/')
                    .all(|part| {
                        !part.is_empty() && part != b"." && part != b".." && !part.contains(&0)
                    }) =>
            {
                Target::Below(path)
            }
            _ => Target::Invalid,
        },
        _ => Target::Invalid,
    }
}
