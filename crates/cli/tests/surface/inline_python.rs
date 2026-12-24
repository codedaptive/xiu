// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const DEF: &str = "def twice(x):\n    return x * 2";
const CALLS: &str = "a = twice(2 + 3)\nb = twice(x=4)\n";
const INLINED: &str = "a = ((2 + 3) * 2)\nb = (4 * 2)\n";
const ID: &str = "calc.py::twice";

enum Case {
    Keep,
    Delete,
    Decorated,
    Stale,
}

fn inline(case: Case, exit: i32, outcome: &str) {
    let s = Scratch::new();
    let file = s.repo.join("calc.py");
    let prefix = if matches!(case, Case::Decorated) { "@trace\n" } else { "" };
    let line = if prefix.is_empty() { 1 } else { 2 };
    let before = format!("{prefix}{DEF}\n{CALLS}");
    fs::write(&file, &before).unwrap();
    let hash = files::hash_bytes(before.as_bytes());
    let symbol = json!({"id":ID, "name":"twice", "kind":"function", "file":"calc.py",
        "start_line":line, "end_line":line + 1, "start_byte":prefix.len(),
        "end_byte":prefix.len() + DEF.len(), "hash":hash, "source":DEF});
    let check = json!({"id":ID, "inlinable":true, "body":"x * 2", "params":[{"name":"x", "text":"x"}],
        "call_sites":[
            {"file":"calc.py", "line":line + 2, "col":4, "end_col":9, "verified":true, "side_effects":false},
            {"file":"calc.py", "line":line + 3, "col":4, "end_col":9, "verified":true, "side_effects":false}],
        "files":[{"file":"calc.py", "hash":hash, "stale":matches!(case, Case::Stale)}],
        "completeness":{"complete":true, "reasons":[]}});
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("TING_SYMBOL", symbol.to_string()).env("TING_INLINE_CHECK", check.to_string())
        .args(["--json", "inline", ID]);
    if matches!(case, Case::Delete) {
        command.arg("--delete");
    }
    let output = command.output().unwrap();
    assert_eq!(output.status.code(), Some(exit), "{output:?}");
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["outcome"], outcome, "{answer}");
    let expected = match case {
        Case::Keep => format!("{DEF}\n{INLINED}"),
        Case::Delete => INLINED.to_owned(),
        Case::Decorated => {
            assert!(answer["reason"].as_str().unwrap().contains("a decorated definition"), "{answer}");
            before
        }
        Case::Stale => before,
    };
    assert_eq!(fs::read(file).unwrap(), expected.as_bytes());
}

#[test]
fn gap_python_inline_calls() {
    inline(Case::Keep, 0, "written");
}

#[test]
fn gap_python_inline_delete() {
    inline(Case::Delete, 0, "written");
}

#[test]
fn gap_python_inline_decorated() {
    inline(Case::Decorated, 1, "refused");
}

#[test]
fn gap_python_inline_stale() {
    inline(Case::Stale, 4, "stale");
}
