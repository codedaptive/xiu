// codechi:test zut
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
fn run_stats_answers_json_and_refuses_an_extra_word() {
    let nothing = |_: &str| None;
    let empty_week = json!({"since": "2025-12-03T00:00:00Z", "repos": [], "total": {"calls": 0, "tokens_saved": 0}});
    let empty_day = json!({"since": "2025-12-09T00:00:00Z", "repos": [], "total": {"calls": 0, "tokens_saved": 0}});
    // (words, the shared --json flag, the JSON figures expected)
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

    assert!(run_stats(&words(&["extra"]), false, &nothing, NOW).is_err());
}
