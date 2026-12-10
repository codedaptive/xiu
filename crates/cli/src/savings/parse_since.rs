use super::{days_from_civil, utc_timestamp};

/// The window a span covers by default: 7 days.
const DEFAULT_SECS: u64 = 7 * 86_400;

/// The start of the `stats` window in unix seconds, from `--since` and the time now.
///
/// None is the last 7 days; `<n>d` and `<n>h` are that many days or hours before now (n is ASCII digits, and a
/// span longer than the time since 1970 starts at 0); `YYYY-MM-DD` is that calendar date, 1970 or later, at 00:00
/// UTC. Anything else is the error.
pub fn parse_since(text: Option<&str>, now_secs: u64) -> Result<u64, String> {
    let Some(text) = text else {
        return Ok(now_secs.saturating_sub(DEFAULT_SECS));
    };
    let span = match text.as_bytes().last() {
        Some(b'd') => count(&text[..text.len() - 1]).map(|n| n.saturating_mul(86_400)),
        Some(b'h') => count(&text[..text.len() - 1]).map(|n| n.saturating_mul(3_600)),
        _ => None,
    };
    match span {
        Some(secs) => Ok(now_secs.saturating_sub(secs)),
        None => date_secs(text).ok_or_else(|| "`--since` takes <n>d, <n>h or a date YYYY-MM-DD".to_string()),
    }
}

/// The number written in ASCII digits, saturating at u64::MAX; None when empty or holding anything else.
fn count(digits: &str) -> Option<u64> {
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(digits.bytes().fold(0u64, |n, b| n.saturating_mul(10).saturating_add(u64::from(b - b'0'))))
}

/// 00:00 UTC of the date `YYYY-MM-DD`, when it is a real calendar date in 1970 or later. A day past the month's
/// end is caught by writing the date back: 2025-02-29 comes back as 2025-03-01.
fn date_secs(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    let shaped = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes.iter().enumerate().all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
    if !shaped {
        return None;
    }
    let (year, month, day) = (count(&text[..4])?, count(&text[5..7])?, count(&text[8..])?);
    if year < 1970 || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    let secs = days_from_civil(year, month, day) * 86_400;
    utc_timestamp(secs).starts_with(text).then_some(secs)
}
