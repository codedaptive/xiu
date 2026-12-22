use serde_json::Value;

use super::{parse_since, savings_paths, stats_json, stats_sum, utc_timestamp};

pub fn read_savings_stats(
    disk: &dyn files::Disk,
    env: &dyn Fn(&str) -> Option<String>,
    now_secs: u64,
    since: Option<&str>,
) -> Result<Value, String> {
    let start = utc_timestamp(parse_since(since, now_secs)?);
    let log_text: String = savings_paths(env)
        .map(|(_, log)| [log.with_extension("jsonl.1"), log])
        .into_iter()
        .flatten()
        .filter_map(|log| String::from_utf8(disk.read(&log).ok()?).ok())
        .collect::<Vec<String>>()
        .join("\n");
    Ok(stats_json(&start, &stats_sum(&log_text, &start)))
}
