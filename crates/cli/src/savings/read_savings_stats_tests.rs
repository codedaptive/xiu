// codechi:test zut
use super::read_savings_stats;
use files::{Disk, MemoryDisk};
use serde_json::json;
use std::path::Path;

#[test]
fn read_savings_stats_totals_the_home_logs() {
    let env = |key: &str| (key == "HOME").then(|| "/home".to_owned());
    let dir = Path::new("/home/.local/state/ccxiu");
    let line = br#"{"time":"1970-01-01T00:00:01Z","folder":"/repo","verb":"write","output_tokens":2,"baseline_tokens":10,"session":"","files":[]}"#;
    for (case, logs, total, repos) in [
        ("missing", &[][..], json!({"calls": 0, "tokens_saved": 0}), json!([])),
        (
            "current and rotated",
            &["savings.jsonl", "savings.jsonl.1"][..],
            json!({"calls": 2, "tokens_saved": 16}),
            json!([{"repo": "/repo", "calls": 2, "tokens_saved": 16}]),
        ),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(dir).unwrap();
        for log in logs {
            disk.write_new(&dir.join(log), line).unwrap();
        }
        let stats = read_savings_stats(&disk, &env, 2, None).unwrap();
        assert_eq!(stats["total"], total, "{case}");
        assert_eq!(stats["repos"], repos, "{case}");
    }
}
