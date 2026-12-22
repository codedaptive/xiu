// codechi:test zut
use serde_json::json;

use super::stats_text;

#[test]
fn stats_text_renders_each_line() {
    let rows = [
        (
            json!({
                "since": "2025-12-03T00:00:00Z",
                "repos": [
                    {"repo": "/r/b", "calls": 1, "tokens_saved": 526_660},
                    {"repo": "/r/a", "calls": 2, "tokens_saved": 150},
                ],
                "total": {"calls": 3, "tokens_saved": 526_810},
                "estimate": "how counted",
            }),
            "stats: tokens saved since 2025-12-03T00:00:00Z (estimates)\n\
             /r/b: 1 calls, 526,660 tokens saved\n\
             /r/a: 2 calls, 150 tokens saved\n\
             total: 3 calls, 526,810 tokens saved\n\
             estimate: how counted\n\
             next: ccxiu stats --since 30d to look further back\n",
        ),
        (
            json!({
                "since": "2025-12-09T12:00:00Z",
                "repos": [],
                "total": {"calls": 0, "tokens_saved": 0},
                "estimate": "how counted",
            }),
            "stats: tokens saved since 2025-12-09T12:00:00Z (estimates)\n\
             total: 0 calls, 0 tokens saved\n\
             estimate: how counted\n\
             next: ccxiu stats --since 30d to look further back\n",
        ),
    ];
    for (stats, want) in rows {
        assert_eq!(stats_text(&stats), want, "{stats}");
    }
}
