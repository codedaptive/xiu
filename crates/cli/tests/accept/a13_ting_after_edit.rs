use crate::support::{ccxiu, parse, scratch_env, Item, Scratch, TingIndex};
use serde_json::Value;
use std::process::Command;

#[test]
#[ignore]
fn a13_symbol_edit_ting_answers_at_once() {
    let item = Item::with_ting("A13", "Ting returns the edited source immediately");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a13");
    let original = b"pub fn keep_before() -> u32 {\n    1\n}\n\n\
        pub fn target() -> u32 {\n    2\n}\n\n\
        pub fn keep_after() -> u32 {\n    3\n}\n";
    s.write("src/lib.rs", original);
    let s = TingIndex::init(s);

    let edit = ccxiu(&s, "edit")
        .positional("src/lib.rs::target")
        .arg("old_source", "pub fn target() -> u32 {\n    2\n}")
        .arg("new_source", "pub fn target() -> u32 {\n    20\n}")
        .run();
    assert_eq!(edit.code, 0, "{}", edit.describe());
    let mut out = Command::new("ccting");
    scratch_env(&mut out, s.home());
    let out = out
        .args(["symbol", "--path"])
        .arg(s.repo())
        .args(["--json", "src/lib.rs::target"])
        .output()
        .expect("run ccting symbol");
    assert!(out.status.success(), "ccting symbol: {}", String::from_utf8_lossy(&out.stderr));
    let symbol = parse(String::from_utf8_lossy(&out.stdout).trim()).expect("symbol JSON");
    assert_eq!(symbol.get("source").and_then(Value::as_str), Some("pub fn target() -> u32 {\n    20\n}"));
}
