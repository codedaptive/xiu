// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

#[test]
fn python_to_rust_is_refused_without_writes() {
    const ID: &str = "source.py::get";
    const SOURCE: &str = "def get():\n    return 1";
    const TARGET: &str = "fn keep() {}\n";
    let s = Scratch::new();
    fs::write(s.repo.join("source.py"), SOURCE).unwrap();
    fs::write(s.repo.join("target.rs"), TARGET).unwrap();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("TING_CHANGED", s.repo.join("changed.log"));
    command.env("TING_SYMBOL", json!({
        "id":ID, "name":"get", "kind":"function", "file":"source.py",
        "start_line":1, "end_line":2, "start_byte":0, "end_byte":SOURCE.len(),
        "hash":files::hash_bytes(SOURCE.as_bytes()), "source":SOURCE
    }).to_string());
    let out = command.args(["--json", "move", ID, "target.rs"]).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "refused", "{answer}");
    assert_eq!(answer["reason"], "target.rs: expected a python file", "{answer}");
    assert_eq!(fs::read(s.repo.join("source.py")).unwrap(), SOURCE.as_bytes());
    assert_eq!(fs::read(s.repo.join("target.rs")).unwrap(), TARGET.as_bytes());
    assert!(!s.repo.join("changed.log").exists());
}
