// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

#[test]
fn inline_invalid_utf8_before_definition() {
    let s = Scratch::new();
    let mut command = s.command();
    let definition = b"/* \xff */ pub fn plus_one(x: i32) -> i32 { x + 1 }\n";
    let caller = "pub fn run() -> i32 { plus_one(2 + 3) }\n";
    fs::write(s.repo.join("definition.rs"), definition).unwrap();
    fs::write(s.repo.join("caller.rs"), caller).unwrap();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    let id = "definition.rs::plus_one";
    let hash = files::hash_bytes(definition);
    command.env("TING_SYMBOL", json!({
        "id": id, "name": "plus_one", "kind": "function", "file": "definition.rs",
        "start_line": 1, "end_line": 1, "start_byte": 8, "end_byte": definition.len() - 1,
        "hash": hash, "source": "pub fn plus_one(x: i32) -> i32 { x + 1 }"
    }).to_string());
    command.env("TING_INLINE_CHECK", json!({
        "id": id, "inlinable": true, "body": "x + 1", "params": [{"name": "x", "text": "x: i32"}],
        "call_sites": [{"file": "caller.rs", "line": 1, "col": 22, "end_col": 30, "verified": true, "side_effects": false}],
        "files": [
            {"file": "definition.rs", "hash": hash, "stale": false},
            {"file": "caller.rs", "hash": files::hash_bytes(caller.as_bytes()), "stale": false}
        ],
        "completeness": {"complete": true, "reasons": []}
    }).to_string());
    let out = command.args(["--json", "inline", id]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{} {}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "written", "{answer}");
    assert_eq!(fs::read_to_string(s.repo.join("caller.rs")).unwrap(), "pub fn run() -> i32 { ((2 + 3) + 1) }\n");
    assert_eq!(fs::read(s.repo.join("definition.rs")).unwrap(), definition);
}
