// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

#[test]
fn delete_leading_comment_goes_with_the_symbol() {
    let s = Scratch::new();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    let answers = s.repo.join("answers");
    fs::create_dir(&answers).unwrap();
    let content = "#[a] /* c */ pub fn root() {}\nfn other() {}\n";
    fs::write(s.repo.join("lib.rs"), content).unwrap();
    let symbol = json!({
        "id": "lib.rs::root", "file": "lib.rs", "name": "root", "kind": "function",
        "start_line": 1, "end_line": 1, "start_byte": 13, "end_byte": 29,
        "source": "pub fn root() {}", "hash": files::hash_bytes(content.as_bytes())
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
    assert_eq!(out.status.code(), Some(0), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "written", "{answer}");
    assert_eq!(fs::read_to_string(s.repo.join("lib.rs")).unwrap(), "fn other() {}\n");
}
