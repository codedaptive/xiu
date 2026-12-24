// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

const DEF: &str = "export function x() {}\nexport function $x() {}\n";
const USES: &str = "import { x, $x } from \"./a\";\nx();\n$x();\n";

fn rename(name: &str, new_name: &str, line: u32, col: u32, end_col: u32, import_col: u32, import_end: u32,
    expected_def: &[u8], expected_uses: &[u8], inside_dollar: bool) {
    let s = Scratch::new();
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    fs::create_dir(s.repo.join("src")).unwrap();
    let def = s.repo.join("src/a.ts");
    let uses = s.repo.join("src/b.ts");
    fs::write(&def, DEF).unwrap();
    fs::write(&uses, USES).unwrap();
    let id = format!("src/a.ts::{name}");
    let source = if line == 1 { "export function x() {}\n" } else { "export function $x() {}\n" };
    let start = if line == 1 { 0 } else { "export function x() {}\n".len() };
    let hash = files::hash_bytes(DEF.as_bytes());
    command.env("TING_SYMBOL", json!({"id":id,"name":name,"kind":"function","file":"src/a.ts",
        "start_line":line,"end_line":line,"start_byte":start,"end_byte":start + source.len() - 1,
        "hash":hash,"source":source}).to_string());
    let mut places = vec![
        json!({"file":"src/a.ts","line":line,"col":col,"end_col":end_col,"kind":"definition","verified":true}),
        json!({"file":"src/b.ts","line":1,"col":import_col,"end_col":import_end,"kind":"import","verified":true}),
        json!({"file":"src/b.ts","line":line + 1,"col":0,"end_col":end_col - col,"kind":"use","verified":true})];
    if inside_dollar {
        places.push(json!({"file":"src/b.ts","line":3,"col":1,"end_col":2,"kind":"use","verified":true}));
    }
    command.env("TING_REFERENCES", json!({"id":id,"places":places,
        "files":[{"file":"src/a.ts","hash":hash,"stale":false},
                 {"file":"src/b.ts","hash":files::hash_bytes(USES.as_bytes()),"stale":false}],
        "completeness":{"complete":true}}).to_string());
    let out = command.args(["--json", "rename", &id, new_name]).output().unwrap();
    assert_eq!(out.status.code(), Some(if inside_dollar { 1 } else { 0 }), "{out:?}");
    let answer: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(answer["outcome"], if inside_dollar { "refused" } else { "written" }, "{answer}");
    if inside_dollar {
        assert!(answer["reason"].as_str().unwrap().contains("src/b.ts"), "{answer}");
    }
    assert_eq!(fs::read(def).unwrap(), expected_def);
    assert_eq!(fs::read(uses).unwrap(), expected_uses);
}

#[test]
fn typescript_rename_bare_x_places() {
    rename("x", "y", 1, 16, 17, 9, 10,
        b"export function y() {}\nexport function $x() {}\n",
        b"import { y, $x } from \"./a\";\ny();\n$x();\n", false);
}

#[test]
fn typescript_rename_dollar_name() {
    rename("$x", "$y", 2, 16, 18, 12, 14,
        b"export function x() {}\nexport function $y() {}\n",
        b"import { x, $y } from \"./a\";\nx();\n$y();\n", false);
}

#[test]
fn typescript_rename_refuses_x_inside_dollar() {
    rename("x", "y", 1, 16, 17, 9, 10, DEF.as_bytes(), USES.as_bytes(), true);
}
