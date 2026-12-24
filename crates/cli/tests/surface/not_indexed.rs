// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const OLD: &str = "def target(x: int) -> int: ...";
const NEW: &str = "def target(x: int) -> str: ...";

fn unavailable(args: &[&str], not_indexed: Value, reason: &str) {
    const STUB: &[u8] = b"def target(x: int) -> int: ...\n";
    let s = Scratch::new();
    fs::write(s.repo.join("lib.pyi"), STUB).unwrap();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("TING_CHANGED", s.repo.join("changed.log"));
    command.env("TING_SYMBOL", json!({
        "id": "lib.pyi::target", "file": "lib.pyi",
        "hash": files::hash_bytes(STUB), "not_indexed": not_indexed
    }).to_string());
    let out = command.arg("--json").args(args).output().unwrap();
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], "unavailable", "{answer}");
    assert_eq!(answer["reason"], reason, "{answer}");
    assert_eq!(answer["next"], "change lib.pyi with edit-file, which needs no symbol answer", "{answer}");
    assert_eq!(answer["files"], json!([]), "{answer}");
    assert_eq!(fs::read(s.repo.join("lib.pyi")).unwrap(), STUB);
    assert!(!s.repo.join("changed.log").exists());
}

#[test]
fn not_indexed_delete_is_unavailable_without_writes() {
    for not_indexed in [json!(true), json!("pyi is not a supported language")] {
        unavailable(&["delete", "lib.pyi::target"], not_indexed, "lib.pyi is not in Ting's index");
    }
}

#[test]
fn not_indexed_edit_is_unavailable_without_writes() {
    unavailable(
        &["edit", "lib.pyi::target", "--old-source", OLD, "--new-source", NEW],
        json!(true), "lib.pyi is not in Ting's index",
    );
}

#[test]
fn not_indexed_batch_edit_is_unavailable_without_writes() {
    let items = json!([{"op":"edit", "symbol":"lib.pyi::target", "old_source":OLD, "new_source":NEW}]);
    unavailable(&["batch", "--items", &items.to_string()], json!(true), "item 0: lib.pyi is not in Ting's index");
}
