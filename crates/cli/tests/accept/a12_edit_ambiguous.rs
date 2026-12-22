use crate::support::{ccxiu, Item, Scratch, TingIndex};
use serde_json::Value;

#[test]
#[ignore]
fn a12_symbol_edit_ambiguous_name() {
    let item = Item::with_ting("A12", "edit lists both matches for an ambiguous name");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a12");
    let original = b"pub fn twin() {}\n";
    s.write("src/a.rs", original);
    s.write("src/b.rs", original);
    let s = TingIndex::init(s);

    let edit = ccxiu(&s, "edit")
        .positional("twin")
        .arg("old_source", "pub fn twin() {}")
        .arg("new_source", "pub fn twin() -> u8 { 0 }")
        .run();
    assert_eq!(edit.code, 1, "{}", edit.describe());
    assert_eq!(edit.outcome(), "refused", "{}", edit.describe());
    let answer = edit.answer();
    let candidates = answer.get("candidates").and_then(Value::as_array).expect("candidates array");
    assert_eq!(candidates.len(), 2, "{}", edit.describe());
    for (id, file) in [("src/a.rs::twin", "src/a.rs"), ("src/b.rs::twin", "src/b.rs")] {
        let found = candidates.iter().any(|candidate| {
            candidate.get("id").and_then(Value::as_str) == Some(id)
                && candidate.get("file").and_then(Value::as_str) == Some(file)
                && candidate.get("start_line").and_then(Value::as_i64) == Some(1)
        });
        assert!(found, "missing {id} at {file}:1\n{}", edit.describe());
        assert_eq!(s.read(file), original);
    }
}
