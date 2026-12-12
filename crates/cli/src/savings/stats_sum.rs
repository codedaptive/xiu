use std::collections::BTreeMap;

use serde_json::Value;

use super::RepoStats;

/// The calls and tokens saved per repository in the savings log's text, for the lines at or after `since`.
///
/// `since` is RFC 3339 to the second (`YYYY-MM-DDTHH:MM:SSZ`), the form the log writes, so the times compare as
/// strings. A line counts when it is a JSON object with a string `time` and `folder` and numbers
/// `baseline_tokens` and `output_tokens`; it adds one call to its folder and baseline minus output, floored at 0.
/// Other lines are skipped. Sorted by tokens saved, most first, then by repository.
pub fn stats_sum(log_text: &str, since: &str) -> Vec<RepoStats> {
    let mut sums: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for (folder, saved) in log_text.lines().filter_map(|line| counted(line, since)) {
        let sum = sums.entry(folder).or_default();
        sum.0 += 1;
        sum.1 = sum.1.saturating_add(saved);
    }
    let mut repos: Vec<RepoStats> =
        sums.into_iter().map(|(repo, (calls, tokens_saved))| RepoStats { repo, calls, tokens_saved }).collect();
    repos.sort_by(|a, b| b.tokens_saved.cmp(&a.tokens_saved).then_with(|| a.repo.cmp(&b.repo)));
    repos
}

/// The folder and tokens saved of one log line inside the window.
fn counted(line: &str, since: &str) -> Option<(String, u64)> {
    let entry: Value = serde_json::from_str(line).ok()?;
    let time = entry.get("time")?.as_str()?;
    let folder = entry.get("folder")?.as_str()?;
    let baseline = entry.get("baseline_tokens")?.as_u64()?;
    let output = entry.get("output_tokens")?.as_u64()?;
    (time >= since).then(|| (folder.to_string(), baseline.saturating_sub(output)))
}
