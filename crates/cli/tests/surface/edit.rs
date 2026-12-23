// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

pub(super) const BEFORE: &str = "// before\npub fn f() {}\n\npub fn g() {}\n";
pub(super) const AFTER: &str = "// before\npub fn f() { 1; }\n\npub fn g() {}\n";
pub(super) const OLD: &str = "pub fn f() {}";
pub(super) const NEW: &str = "pub fn f() { 1; }";

pub(super) fn found() -> String {
    json!({"id":"lib.rs::f", "name":"f", "kind":"function", "file":"lib.rs",
        "start_line":2, "end_line":2, "start_byte":10, "end_byte":23,
        "hash":files::hash_bytes(BEFORE.as_bytes()), "source":OLD}).to_string()
}

fn edit_row(row: &str) {
    let s = Scratch::new();
    fs::write(s.repo.join("lib.rs"), BEFORE).unwrap();
    let mut command = s.command();
    let parse = if row == "parse" {
        r#"{"parses":false,"errors":[{"line":7,"col":4,"message":"syntax error"}]}"#
    } else { r#"{"parses":true}"# };
    s.fake_ting(&mut command, parse);
    let ambiguous = row == "ambiguous_json" || row == "ambiguous_text";
    let symbol = if ambiguous {
        json!({"candidates":[
            {"id":"lib.rs::f", "name":"f", "kind":"function", "file":"lib.rs", "start_line":2, "end_line":2, "start_byte":10, "end_byte":23, "hash":"unused"},
            {"id":"other.rs::f", "name":"f", "kind":"function", "file":"other.rs", "start_line":9, "end_line":9, "start_byte":0, "end_byte":13, "hash":"unused"}
        ]}).to_string()
    } else { found() };
    command.env("TING_SYMBOL", symbol);
    if row != "ambiguous_text" { command.arg("--json"); }
    command.args(["edit", if ambiguous { "f" } else { "lib.rs::f" }, "--old-source", OLD, "--new-source", NEW]);
    if row == "dry_run" { command.arg("--dry-run"); }
    let output = command.output().unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    let expected_exit = if ambiguous || row == "parse" { 1 } else { 0 };
    assert_eq!(output.status.code(), Some(expected_exit), "{row}: stdout: {text}; stderr: {}", String::from_utf8_lossy(&output.stderr));
    if row == "ambiguous_text" {
        let candidates: Vec<_> = text.lines().filter(|line| line.starts_with("candidate: ")).collect();
        assert_eq!(candidates, ["candidate: lib.rs::f (lib.rs:2)", "candidate: other.rs::f (other.rs:9)"]);
        assert!(text.lines().last().unwrap().starts_with("next: "), "{text}");
    } else {
        let answer: Value = serde_json::from_str(&text).unwrap();
        let outcome = if ambiguous || row == "parse" { "refused" } else if row == "dry_run" { "planned" } else { "written" };
        assert_eq!(answer["outcome"], outcome, "{text}");
        if ambiguous {
            assert_eq!(answer["candidates"], json!([
                {"id":"lib.rs::f", "file":"lib.rs", "start_line":2},
                {"id":"other.rs::f", "file":"other.rs", "start_line":9}
            ]));
            let reason = answer["reason"].as_str().unwrap();
            assert_eq!(reason, "f names 2 symbols, so nothing was changed.");
        } else if row == "parse" {
            let reason = answer["reason"].as_str().unwrap();
            assert_eq!(reason, "lib.rs would not parse: line 7, column 4 (column counted from 0 in UTF-16 units): syntax error");
        } else {
            assert_eq!(answer["files"][0]["path"], "lib.rs");
            if row == "write" { assert_eq!(answer["files"][0]["new_hash"], files::hash_bytes(AFTER.as_bytes())); }
        }
    }
    assert_eq!(fs::read_to_string(s.repo.join("lib.rs")).unwrap(), if row == "write" { AFTER } else { BEFORE });
}

macro_rules! edit_rows {
    ($($name:ident => $row:literal),* $(,)?) => { $(#[test] fn $name() { edit_row($row); })* };
}
edit_rows! {
    edit_write => "write",
    edit_dry_run => "dry_run",
    edit_ambiguous_json => "ambiguous_json",
    edit_ambiguous_text => "ambiguous_text",
    edit_parse_failure => "parse",
}

#[cfg(unix)]
fn edit_outside_walls_unreadable(dry_run: bool) {
    use std::os::unix::fs::PermissionsExt;
    let s = Scratch::new();
    fs::create_dir(s.repo.join("inside")).unwrap();
    let file = s.repo.join("lib.rs");
    fs::write(&file, BEFORE).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&file).is_ok() {
        fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
        panic!("cannot prove the file is never read: a mode-000 file is readable here (running as root)");
    }
    let mut command = s.command();
    s.fake_ting(&mut command, r#"{"parses":true}"#);
    command.env("CODETEAM_ZONE_WALLS", "inside").env("TING_SYMBOL", found());
    command.args(["--json", "edit", "lib.rs::f", "--old-source", OLD, "--new-source", NEW]);
    if dry_run { command.arg("--dry-run"); }
    let output = command.output().unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o644)).unwrap();
    let text = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(1), "stdout: {text}; stderr: {}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(answer["outcome"], "refused");
    assert_eq!(answer["reason"], "lib.rs: outside the zone walls: lib.rs");
    assert_eq!(fs::read(&file).unwrap(), BEFORE.as_bytes());
}

#[cfg(unix)]
macro_rules! edit_outside_walls_rows {
    ($($name:ident => $dry_run:literal),* $(,)?) => {
        $(#[test] fn $name() { edit_outside_walls_unreadable($dry_run); })*
    };
}
#[cfg(unix)]
edit_outside_walls_rows! {
    edit_outside_walls_unreadable_write => false,
    edit_outside_walls_unreadable_dry_run => true,
}
