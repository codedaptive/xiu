use crate::support::{ccxiu, Item, Scratch, TingIndex};
use serde_json::Value;

#[test]
#[ignore]
fn a11_symbol_edit_parse_failure() {
    let item = Item::with_ting("A11", "edit refuses invalid source at the parser location");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a11");
    let original = b"pub fn keep_before() -> u32 {\n    1\n}\n\n\
        pub fn target() -> u32 {\n    2\n}\n\n\
        pub fn keep_after() -> u32 {\n    3\n}\n";
    s.write("src/lib.rs", original);
    let s = TingIndex::init(s);

    let edit = ccxiu(&s, "edit")
        .positional("src/lib.rs::target")
        .arg("old_source", "pub fn target() -> u32 {\n    2\n}")
        .arg("new_source", "pub fn target() -> u32 {\n    let = ;\n}")
        .run();
    assert_eq!(edit.code, 1, "{}", edit.describe());
    assert_eq!(edit.outcome(), "refused", "{}", edit.describe());
    let answer = edit.answer();
    let reason = answer.get("reason").and_then(Value::as_str).expect("refusal reason");
    assert!(reason.contains("line 6, column 4 ("), "{}", edit.describe());
    assert_eq!(s.read("src/lib.rs"), original);
}
