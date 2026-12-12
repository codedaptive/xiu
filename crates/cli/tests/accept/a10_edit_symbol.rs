use crate::support::{ccxiu, sha256_hex, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn a10_symbol_edit_changes_only_its_lines() {
    let item = Item::with_ting("A10", "edit changes only the named symbol’s lines");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("a10");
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
    assert_eq!(edit.outcome(), "written", "{}", edit.describe());
    let expected = b"pub fn keep_before() -> u32 {\n    1\n}\n\n\
        pub fn target() -> u32 {\n    20\n}\n\n\
        pub fn keep_after() -> u32 {\n    3\n}\n";
    assert_eq!(s.read("src/lib.rs"), expected, "file bytes after edit\n{}", edit.describe());
    assert_eq!(edit.new_hash(0), sha256_hex(expected), "{}", edit.describe());
}
