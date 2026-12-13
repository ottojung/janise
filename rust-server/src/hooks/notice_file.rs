use std::path::Path;

pub const NOTICE_FILE: &str = "JANISE_NOTISE.md";

/// Whether `path` is a directory holding only its deletion notice.
pub fn only_notice(path: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(path) else {
        return false;
    };
    let names: Vec<_> = entries.take(2).flatten().map(|e| e.file_name()).collect();
    names.len() == 1 && names[0] == NOTICE_FILE
}

pub fn write_notice(path: &Path, reason: &str, retained: bool) -> Result<(), String> {
    let action = if reason.starts_with("Moved to bin") {
        "Moved to bin"
    } else {
        "Deleted"
    };
    let text = format!("# {action} by Janise\n\n{reason}\n");
    if !retained {
        std::fs::create_dir(path).map_err(|e| e.to_string())?;
    }
    super::create_once(&path.join(NOTICE_FILE), |file| {
        use std::io::Write;
        file.write_all(text.as_bytes())
    })
    .map_err(|e| format!("cannot write notice in {}: {e}", path.display()))
}
