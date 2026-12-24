// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

#[test]
fn delete_refused_when_other_code_shares_the_line() {
    let mut failed = Vec::new();
    for (row, content, line, start, end, reason) in [
        (
            "code_after_symbol",
            "fn root() {} fn keep() {}\nfn other() {}\n",
            1,
            0,
            12,
            "lib.rs:1: other code shares the symbol's line",
        ),
        (
            "code_before_symbol",
            "fn keep() {}\nfn other() {} fn root() {}\n",
            2,
            27,
            39,
            "lib.rs:2: other code shares the symbol's line",
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let s = Scratch::new();
            let mut command = s.command();
            s.fake_ting(&mut command, r#"{"parses":true}"#);
            let answers = s.repo.join("answers");
            fs::create_dir(&answers).unwrap();
            fs::write(s.repo.join("lib.rs"), content.as_bytes()).unwrap();
            let symbol = json!({
                "id": "lib.rs::root", "file": "lib.rs", "name": "root", "kind": "function",
                "start_line": line, "end_line": line, "start_byte": start, "end_byte": end,
                "source": "fn root() {}", "hash": files::hash_bytes(content.as_bytes())
            });
            fs::write(answers.join("symbol-lib.rs__root"), symbol.to_string()).unwrap();
            let reachable = json!({
                "id": "lib.rs::root", "reached": false, "by": [], "from_outside": false,
                "files": [], "completeness": {"complete": true}
            });
            fs::write(answers.join("reachable-lib.rs__root"), reachable.to_string()).unwrap();
            command.env("TING_DIR", &answers).env(
                "TING_ORPHANED_BY",
                json!({"ids": ["lib.rs::root"], "orphaned": [], "files": [], "completeness": {"complete": true}}).to_string(),
            );
            let out = command.args(["--json", "delete", "lib.rs::root"]).output().unwrap();
            assert_eq!(out.status.code(), Some(1), "{row}: {out:?}");
            let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
            assert_eq!(answer["outcome"], "refused", "{row}: {answer}");
            assert_eq!(answer["reason"], reason, "{row}: {answer}");
            assert_eq!(fs::read(s.repo.join("lib.rs")).unwrap(), content.as_bytes(), "{row}");
        });
        if result.is_err() {
            failed.push(row);
            eprintln!("{row}: failed");
        } else {
            eprintln!("{row}: passed");
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
