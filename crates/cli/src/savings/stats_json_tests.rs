// codechi:test zut
use serde_json::json;

use super::{stats_json, RepoStats};

const ESTIMATE: &str = "characters / 4 of each changed file the agent did not have to read (at most 8 files a call, each once per named session), less the answer's own size";

#[test]
fn stats_json_gives_repos_total_and_how_counted() {
    let two = [
        RepoStats { repo: "/r/b".to_string(), calls: 1, tokens_saved: 500 },
        RepoStats { repo: "/r/a".to_string(), calls: 2, tokens_saved: 150 },
    ];
    let rows = [
        (
            &two[..],
            json!({
                "since": "2025-12-03T00:00:00Z",
                "repos": [
                    {"repo": "/r/b", "calls": 1, "tokens_saved": 500},
                    {"repo": "/r/a", "calls": 2, "tokens_saved": 150},
                ],
                "total": {"calls": 3, "tokens_saved": 650},
                "estimate": ESTIMATE,
            }),
        ),
        (
            &[][..],
            json!({
                "since": "2025-12-03T00:00:00Z",
                "repos": [],
                "total": {"calls": 0, "tokens_saved": 0},
                "estimate": ESTIMATE,
            }),
        ),
    ];
    for (repos, want) in rows {
        assert_eq!(stats_json("2025-12-03T00:00:00Z", repos), want, "{repos:?}");
    }
}
