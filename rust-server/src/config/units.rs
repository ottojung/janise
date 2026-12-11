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

/// Parse a positive interval such as `300 seconds`, `5 minutes` or `10 days`.
pub fn seconds(text: &str) -> Result<Duration, String> {
    let (count, unit) = text.split_once(' ').unwrap_or((text, ""));
    let factor = match unit {
        "second" | "seconds" => 1,
        "minute" | "minutes" => 60,
        "day" | "days" => 86_400,
        _ => 0,
    };
    let count = count.parse::<u64>().ok().filter(|n| *n > 0 && factor > 0);
    let count = count.and_then(|n| n.checked_mul(factor));
    let count = count
        .ok_or_else(|| format!("{text:?} is not a positive number of seconds, minutes or days"))?;
    Ok(Duration::from_secs(count))
}
