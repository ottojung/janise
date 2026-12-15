use super::{OsString, config};

pub(super) fn positive(value: &OsString, memory: bool) -> Result<u64, String> {
    let s = value.to_str().ok_or("limit must be UTF-8")?;
    let n = s
        .parse::<u64>()
        .ok()
        .or_else(|| if memory { config::bytes(s).ok() } else { None });
    n.filter(|&n| n > 0)
        .ok_or_else(|| format!("invalid positive limit {value:?}"))
}
