use super::run_stats;
use serde_json::{json, Value};

/// 2025-12-10T00:00:00Z.
const NOW: u64 = 1_765_324_800;

fn words(line: &[&str]) -> Vec<String> {
    line.iter().map(|word| word.to_string()).collect()
}

/// The JSON answer's window, repositories and total, leaving out the sentence on how the figures are counted.
fn figures(text: &str) -> Value {
    let stats: Value = serde_json::from_str(text).expect("JSON");
    json!({"since": stats["since"], "repos": stats["repos"], "total": stats["total"]})
}

#[test]
fn run_stats_answers_text_or_json_and_refuses_bad_words() {
    let nothing = |_: &str| None;
    let empty_week = json!({"since": "2025-12-03T00:00:00Z", "repos": [], "total": {"calls": 0, "tokens_saved": 0}});
    let empty_day = json!({"since": "2025-12-09T00:00:00Z", "repos": [], "total": {"calls": 0, "tokens_saved": 0}});
    // (words, the shared --json flag, the JSON figures expected, or None for a text answer)
    let json_rows: Vec<(Vec<String>, bool, Value)> = vec![
        (words(&["--json"]), false, empty_week.clone()),
        (words(&[]), true, empty_week),
        (words(&["--since", "24h", "--json"]), false, empty_day),
    ];
    for (line, json, expected) in json_rows {
        let text = run_stats(&line, json, &nothing, NOW).expect("answered");
        assert!(text.ends_with('\n'), "{line:?}: {text}");
        assert_eq!(figures(&text), expected, "{line:?}");
    }

    let text = run_stats(&[], false, &nothing, NOW).expect("answered");
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.first(), Some(&"stats: tokens saved since 2025-12-03T00:00:00Z (estimates)"), "{text}");
    assert!(lines.contains(&"total: 0 calls, 0 tokens saved"), "{text}");
    assert!(lines.last().is_some_and(|line| line.starts_with("next:")), "{text}");

    for line in [words(&["--since", "bad"]), words(&["extra"])] {
        assert!(run_stats(&line, false, &nothing, NOW).is_err(), "{line:?}");
    }
}
