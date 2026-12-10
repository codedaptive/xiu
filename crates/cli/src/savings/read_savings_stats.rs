use std::fs;

use serde_json::Value;

use super::{parse_since, savings_paths, stats_json, stats_sum, utc_timestamp};

/// The `stats` answer as JSON: the recorded estimates in `savings.jsonl.1` and `savings.jsonl` since the window's
/// start (`since`, as `parse_since` reads it; the last 7 days when None), per repository and in total. A missing
/// log file, or no home folder, reads as an empty log. The error is `parse_since`'s.
pub fn read_savings_stats(
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    since: Option<&str>,
) -> Result<Value, String> {
    let start = utc_timestamp(parse_since(since, now_secs)?);
    let log_text: String = savings_paths(env)
        .map(|(_, log)| [log.with_extension("jsonl.1"), log])
        .into_iter()
        .flatten()
        .filter_map(|log| fs::read_to_string(log).ok())
        .collect::<Vec<String>>()
        .join("\n");
    Ok(stats_json(&start, &stats_sum(&log_text, &start)))
}
