//! The reversible text form of paths in the registry, the agent's JSON and
//! listings. Valid UTF-8 stays readable; `%` and every byte that is not
//! valid UTF-8 become `%XX` with two uppercase hexadecimal digits.

use std::ffi::OsString;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

pub fn encode(path: &Path) -> String {
    let mut text = String::new();
    for chunk in path.as_os_str().as_bytes().utf8_chunks() {
        for character in chunk.valid().chars() {
            match character {
                '%' => text.push_str("%25"),
                _ => text.push(character),
            }
        }
        for byte in chunk.invalid() {
            text.push_str(&format!("%{byte:02X}"));
        }
    }
    text
}

pub fn decode(text: &str) -> Result<PathBuf, String> {
    let mut bytes = Vec::new();
    let mut rest = text.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        rest = tail;
        if first != b'%' {
            bytes.push(first);
            continue;
        }
        let digits = tail
            .get(..2)
            .filter(|d| d.iter().all(u8::is_ascii_hexdigit));
        let digits = digits.ok_or_else(|| format!("invalid % escape in path {text:?}"))?;
        let digits = std::str::from_utf8(digits).map_err(|e| e.to_string())?;
        bytes.push(u8::from_str_radix(digits, 16).map_err(|e| e.to_string())?);
        rest = &tail[2..];
    }
    Ok(PathBuf::from(OsString::from_vec(bytes)))
}
