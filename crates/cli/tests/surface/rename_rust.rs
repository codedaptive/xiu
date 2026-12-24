// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const DEF: &str = "pub fn get() {}\n";
const USES: &str = "fn caller() {\n    get();\n    other::get();\n}\n";
const ID: &str = "src/lib.rs::get";

fn rename(row: &str, code: i32, outcome: &str) -> Value {
    let s = Scratch::new();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    fs::create_dir(s.repo.join("src")).unwrap();
    let def = s.repo.join("src/lib.rs");
    let uses = s.repo.join("caller.rs");
    let original = if row == "hash" { "fn changed() {}\n" } else { USES };
    fs::write(&def, DEF).unwrap();
    fs::write(&uses, original).unwrap();
    if row == "walls" { command.env("CODETEAM_ZONE_WALLS", "src"); }
    let hash = files::hash_bytes(DEF.as_bytes());
    command.env("TING_SYMBOL", json!({"id":ID,"name":"get","kind":"function","file":"src/lib.rs",
        "start_line":1,"end_line":1,"start_byte":0,"end_byte":15,"hash":hash,"source":DEF}).to_string());
    command.env("TING_REFERENCES", json!({"id":ID,"places":[
        {"file":"src/lib.rs","line":1,"col":7,"end_col":10,"kind":"definition","verified":true},
        {"file":"caller.rs","line":2,"col":4,"end_col":7,"kind":"use","verified":true},
        {"file":"caller.rs","line":3,"col":11,"end_col":14,"kind":"use","verified":false}],
        "files":[{"file":"src/lib.rs","hash":hash,"stale":false},
                 {"file":"caller.rs","hash":files::hash_bytes(USES.as_bytes()),"stale":row == "stale"}],
        "completeness":{"complete":true}}).to_string());
    let out = command.args(["--json", "rename", ID, "fetch"]).output().unwrap();
    assert_eq!(out.status.code(), Some(code), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], outcome, "{answer}");
    if code == 0 {
        assert_eq!(fs::read(def).unwrap(), b"pub fn fetch() {}\n");
        assert_eq!(fs::read(uses).unwrap(), b"fn caller() {\n    fetch();\n    other::get();\n}\n");
    } else {
        assert!(answer["reason"].as_str().unwrap().contains("caller.rs"), "{answer}");
        assert_eq!(fs::read_to_string(def).unwrap(), DEF);
        assert_eq!(fs::read_to_string(uses).unwrap(), original);
    }
    answer
}

#[test]
fn gap_rust_rename_unverified() {
    let answer = rename("unverified", 0, "written");
    assert_eq!(answer["unverified"], json!([{"file":"caller.rs","line":3,"column":11}]));
}

#[test]
fn gap_rust_rename_stale() {
    rename("stale", 4, "stale");
}

#[test]
fn gap_rust_rename_hash() {
    rename("hash", 4, "stale");
}

#[test]
fn gap_rust_rename_walls() {
    let answer = rename("walls", 1, "refused");
    assert!(answer["reason"].as_str().unwrap().contains("walls"), "{answer}");
}
