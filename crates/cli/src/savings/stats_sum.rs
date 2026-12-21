use std::collections::BTreeMap;

use super::{counted, RepoStats};

pub fn stats_sum(log_text: &str, since: &str) -> Vec<RepoStats> {
    let mut sums: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for (time, folder, _, saved) in log_text.lines().filter_map(counted) {
        if time.as_str() < since {
            continue;
        }
        let sum = sums.entry(folder).or_default();
        sum.0 += 1;
        sum.1 = sum.1.saturating_add(saved);
    }
    let mut repos: Vec<RepoStats> =
        sums.into_iter().map(|(repo, (calls, tokens_saved))| RepoStats { repo, calls, tokens_saved }).collect();
    repos.sort_by(|a, b| b.tokens_saved.cmp(&a.tokens_saved).then_with(|| a.repo.cmp(&b.repo)));
    repos
}
