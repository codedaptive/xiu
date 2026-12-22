// codechi:test zit
use super::{stats_sum, RepoStats};

const SINCE: &str = "2025-12-03T00:00:00Z";

fn line(time: &str, folder: &str, output: u64, baseline: u64) -> String {
    format!(
        "{{\"time\":\"{time}\",\"folder\":\"{folder}\",\"verb\":\"rename\",\"output_tokens\":{output},\"baseline_tokens\":{baseline},\"session\":\"\",\"files\":[]}}"
    )
}

fn repo(repo: &str, calls: u64, tokens_saved: u64) -> RepoStats {
    RepoStats { repo: repo.to_string(), calls, tokens_saved }
}

#[test]
fn stats_sum_sums_each_repository_in_the_window() {
    let rows: Vec<(&str, Vec<String>, Vec<RepoStats>)> = vec![
        ("empty log", vec![], vec![]),
        (
            "two repos, most saved first",
            vec![
                line("2025-12-04T10:00:00Z", "/r/a", 10, 110),
                line("2025-12-05T10:00:00Z", "/r/b", 5, 505),
                line("2025-12-06T10:00:00Z", "/r/a", 20, 70),
            ],
            vec![repo("/r/b", 1, 500), repo("/r/a", 2, 150)],
        ),
        (
            "a line before the window is left out; one at its start counts",
            vec![line("2025-12-02T23:59:59Z", "/r/a", 0, 900), line("2025-12-03T00:00:00Z", "/r/a", 0, 40)],
            vec![repo("/r/a", 1, 40)],
        ),
        (
            "output over baseline counts the call and 0 tokens",
            vec![line("2025-12-04T00:00:00Z", "/r/a", 50, 10)],
            vec![repo("/r/a", 1, 0)],
        ),
        (
            "equal savings sort by repository",
            vec![line("2025-12-04T00:00:00Z", "/r/z", 0, 8), line("2025-12-04T00:00:00Z", "/r/m", 0, 8)],
            vec![repo("/r/m", 1, 8), repo("/r/z", 1, 8)],
        ),
        (
            "lines that are not whole entries are skipped",
            vec![
                "not json".to_string(),
                "{\"time\":\"2025-12-04T00:00:00Z\",\"folder\":\"/r/a\",\"output_tokens\":1}".to_string(),
                "{\"time\":5,\"folder\":\"/r/a\",\"output_tokens\":1,\"baseline_tokens\":9}".to_string(),
                "{\"time\":\"2025-12-04T00:00:00Z\",\"folder\":\"/r/a\",\"output_tokens\":\"1\",\"baseline_tokens\":9}"
                    .to_string(),
                line("2025-12-04T00:00:00Z", "/r/a", 1, 9),
            ],
            vec![repo("/r/a", 1, 8)],
        ),
    ];
    for (case, lines, want) in rows {
        assert_eq!(stats_sum(&lines.join("\n"), SINCE), want, "{case}");
    }
}
