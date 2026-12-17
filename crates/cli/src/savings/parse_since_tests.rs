// codechi:test zut
use super::parse_since;

/// 2025-12-10T12:00:00Z.
const NOW: u64 = 1_765_368_000;

#[test]
fn parse_since_gives_the_window_start() {
    let error = "`--since` takes <n>d, <n>h or a date YYYY-MM-DD";
    let rows: [(Option<&str>, Result<u64, &str>); 20] = [
        (None, Ok(1_764_763_200)),
        (Some("7d"), Ok(1_764_763_200)),
        (Some("0d"), Ok(1_765_368_000)),
        (Some("24h"), Ok(1_765_281_600)),
        (Some("100000d"), Ok(0)),
        (Some("2025-12-10"), Ok(1_765_324_800)),
        (Some("2024-02-29"), Ok(1_709_164_800)),
        (Some("1970-01-01"), Ok(0)),
        (Some("2025-02-29"), Err(error)),
        (Some("2025-13-01"), Err(error)),
        (Some("2025-00-10"), Err(error)),
        (Some("1969-12-31"), Err(error)),
        (Some(""), Err(error)),
        (Some("7"), Err(error)),
        (Some("d"), Err(error)),
        (Some("7w"), Err(error)),
        (Some("-1d"), Err(error)),
        (Some("7D"), Err(error)),
        (Some(" 7d"), Err(error)),
        (Some("2025-1-10"), Err(error)),
    ];
    for (text, want) in rows {
        assert_eq!(parse_since(text, NOW), want.map_err(str::to_string), "{text:?}");
    }
}
