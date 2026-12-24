// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const BEFORE: &str = "seed = 1\n\ndef score():\n    return 1\n\ntotal = score()\n";
const OLD: &str = "def score():\n    return 1";
const NEW: &str = "def score():\n    return 42";

fn score(file: &str) -> Value {
    json!({"id":format!("{file}::score"), "file":file, "name":"score", "kind":"function",
        "start_line":3, "end_line":4, "start_byte":10, "end_byte":10 + OLD.len(),
        "source":OLD, "hash":files::hash_bytes(BEFORE.as_bytes())})
}

fn edit(s: &Scratch, name: &str, replacement: &str, symbol: Value, parse: &str, exit: i32) -> Value {
    fs::write(s.repo.join("game.py"), BEFORE).unwrap();
    let mut command = s.command();
    s.fake_ting(&mut command, parse);
    let output = command.env("TING_SYMBOL", symbol.to_string())
        .args(["--json", "edit", name, "--old-source", OLD, "--new-source", replacement])
        .output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{output:?}");
    serde_json::from_slice(&output.stdout).unwrap()
}

#[test]
fn gap_python_edit_write() {
    let s = Scratch::new();
    let answer = edit(&s, "game.py::score", NEW, score("game.py"), r#"{"parses":true}"#, 0);
    assert_eq!(answer["outcome"], "written");
    assert_eq!(answer["files"][0]["path"], "game.py");
    assert_eq!(answer["files"][0]["new_hash"], "9b48a1040f90144b55145f58b30eb84de7bdb33e6b999ce4e46f8ea9efa2e9c4");
    assert_eq!(fs::read(s.repo.join("game.py")).unwrap(), b"seed = 1\n\ndef score():\n    return 42\n\ntotal = score()\n");
}

#[test]
fn gap_python_edit_parse_failure() {
    let s = Scratch::new();
    let answer = edit(&s, "game.py::score", "def score():\n    = 1", score("game.py"),
        r#"{"parses":false,"errors":[{"line":4,"col":4,"message":"syntax error"}]}"#, 1);
    assert_eq!(answer["outcome"], "refused");
    assert_eq!(answer["reason"], "game.py would not parse: line 4, column 4 (column counted from 0 in UTF-16 units): syntax error");
    assert_eq!(fs::read(s.repo.join("game.py")).unwrap(), BEFORE.as_bytes());
}

#[test]
fn gap_python_edit_ambiguous() {
    let s = Scratch::new();
    fs::write(s.repo.join("other.py"), BEFORE).unwrap();
    let symbols = json!({"candidates":[score("game.py"), score("other.py")]});
    let answer = edit(&s, "score", NEW, symbols, r#"{"parses":true}"#, 1);
    assert_eq!(answer["outcome"], "refused");
    assert_eq!(answer["reason"], "score names 2 symbols, so nothing was changed.");
    assert_eq!(answer["candidates"], json!([
        {"id":"game.py::score", "file":"game.py", "start_line":3},
        {"id":"other.py::score", "file":"other.py", "start_line":3}
    ]));
    for file in ["game.py", "other.py"] {
        assert_eq!(fs::read(s.repo.join(file)).unwrap(), BEFORE.as_bytes());
    }
}
