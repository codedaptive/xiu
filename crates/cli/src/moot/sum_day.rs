use super::DaySummary;
use serde_json::Value;

pub fn sum_day(log_text: &str, folder: &str, day: &str) -> DaySummary {
    let mut summary = DaySummary::default();
    for row in log_text.lines().filter_map(|line| serde_json::from_str::<Value>(line).ok()) {
        if row["folder"] != folder || !row["time"].as_str().is_some_and(|time| time.starts_with(day)) {
            continue;
        }
        let (Some(verb), Some(baseline), Some(output)) = (
            row["verb"].as_str(), row["baseline_tokens"].as_u64(), row["output_tokens"].as_u64(),
        ) else {
            continue;
        };
        *summary.calls.entry(verb.to_owned()).or_default() += 1;
        summary.tokens_saved = summary.tokens_saved.saturating_add(baseline.saturating_sub(output));
    }
    summary
}
