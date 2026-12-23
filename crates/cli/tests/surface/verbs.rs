// codechi:test zit
use super::support::Scratch;
use serde_json::{json, Value};
use std::fs;

fn usage(args: &[&str]) {
    let scratch = Scratch::new();
    let output = scratch.command().arg("--repo").arg(&scratch.repo).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(2), "{args:?}: {output:?}");
    assert!(output.stdout.is_empty(), "{args:?}: {output:?}");
    assert!(!output.stderr.is_empty(), "{args:?}: {output:?}");
}

fn unavailable(args: &[&str], json: bool) {
    let scratch = Scratch::new();
    let original = b"pub fn f() {}\n";
    fs::write(scratch.repo.join("lib.rs"), original).unwrap();
    let mut command = scratch.command();
    if json { command.arg("--json"); }
    let output = command.arg("--repo").arg(&scratch.repo).args(args).output().unwrap();
    assert_eq!(output.status.code(), Some(3), "{args:?}: {output:?}");
    let stdout = std::str::from_utf8(&output.stdout).unwrap();
    if json {
        assert_eq!(stdout.lines().count(), 1, "{stdout}");
        let value = serde_json::from_str::<Value>(stdout).expect("JSON answer");
        assert_eq!(value.get("outcome").expect("outcome in answer"), &json!("unavailable"));
        assert_eq!(value.get("ok").expect("ok in answer"), &json!(false));
        assert!(value.get("reason").expect("reason in answer").as_str().expect("string reason").contains("Ting"));
        assert_eq!(value.get("tokens_saved").expect("tokens_saved in answer"), &json!(0));
    } else {
        assert!(stdout.lines().last().unwrap_or("").starts_with("next: "), "{stdout}");
    }
    assert_eq!(fs::read(scratch.repo.join("lib.rs")).unwrap(), original);
    assert_eq!(fs::read_dir(&scratch.repo).unwrap().count(), 1);
}

macro_rules! usage_rows {
    ($( $name:ident => [$($arg:expr),* $(,)?] ),* $(,)?) => {
        $(#[test] fn $name() { usage(&[$($arg),*]); })*
    };
}

usage_rows! {
    unknown_verb => ["no-such-verb"],
    rename_missing_new_name => ["rename", "a"],
    rename_main_argument_as_flag => ["rename", "--symbol", "a", "b"],
    file_verb_bad_argument => ["edit-file", "--bogus", "1"],
}

macro_rules! unavailable_rows {
    ($( $name:ident => ($json:expr, [$($arg:expr),* $(,)?]) ),* $(,)?) => {
        $(#[test] fn $name() { unavailable(&[$($arg),*], $json); })*
    };
}

unavailable_rows! {
    rename_json => (true, ["rename", "lib.rs::f", "g"]),
    edit_json => (true, ["edit", "lib.rs::f", "--old-source", "old", "--new-source", "new"]),
    move_json => (true, ["move", "lib.rs::f", "other.rs"]),
    inline_json => (true, ["inline", "lib.rs::f"]),
    delete_json => (true, ["delete", "lib.rs::f"]),
    rename_text => (false, ["rename", "lib.rs::f", "g"]),
    rename_dry_run => (true, ["rename", "lib.rs::f", "g", "--dry-run"]),
}
