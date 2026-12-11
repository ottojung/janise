use std::time::Duration;

/// Parse a byte count such as `20GB`. Units are decimal.
pub fn bytes(text: &str) -> Result<u64, String> {
    let digits = text.trim_end_matches(char::is_alphabetic);
    let factor: u64 = match &text[digits.len()..] {
        "B" => 1,
        "KB" => 1_000,
        "MB" => 1_000_000,
        "GB" => 1_000_000_000,
        "TB" => 1_000_000_000_000,
        _ => return Err(format!("{text:?} needs a unit of B, KB, MB, GB or TB")),
    };
    let count: u64 = digits
        .trim()
        .parse()
        .map_err(|_| format!("{text:?} is not a byte count"))?;
    count
        .checked_mul(factor)
        .ok_or_else(|| format!("{text:?} is too large"))
}

/// Parse a positive interval such as `300 seconds`.
pub fn seconds(text: &str) -> Result<Duration, String> {
    let count = text
        .strip_suffix(" seconds")
        .and_then(|n| n.trim().parse::<u64>().ok())
        .filter(|n| *n > 0)
        .ok_or_else(|| format!("{text:?} is not a positive number of seconds"))?;
    Ok(Duration::from_secs(count))
}
