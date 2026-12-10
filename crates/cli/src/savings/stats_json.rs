use serde_json::{json, Value};

use super::RepoStats;

/// How each recorded estimate is counted, as the `stats` answer states it.
const ESTIMATE: &str = "characters / 4 of each changed file the agent did not have to read (at most 8 files a call, \
                        each once per named session), less the answer's own size";

/// The `stats` answer as JSON: the window's start, each repository's sums, the total, and how they are counted.
pub fn stats_json(since: &str, repos: &[RepoStats]) -> Value {
    let calls: u64 = repos.iter().map(|r| r.calls).sum();
    let tokens_saved = repos.iter().fold(0u64, |sum, r| sum.saturating_add(r.tokens_saved));
    json!({
        "since": since,
        "repos": repos
            .iter()
            .map(|r| json!({"repo": r.repo, "calls": r.calls, "tokens_saved": r.tokens_saved}))
            .collect::<Vec<Value>>(),
        "total": {"calls": calls, "tokens_saved": tokens_saved},
        "estimate": ESTIMATE,
    })
}
