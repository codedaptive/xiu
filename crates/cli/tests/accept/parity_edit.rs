use crate::support::{ccxiu, sha256_hex, Item, Scratch, TingIndex};

fn check_edit(s: Scratch, path: &str, original: &[u8], old: &str, invalid: &str, new: &str, expected: &[u8]) {
    s.write(path, original);
    let s = TingIndex::init(s);
    let edit = |source: &str| {
        ccxiu(&s, "edit")
            .positional(&format!("{path}::target"))
            .arg("old_source", old)
            .arg("new_source", source)
            .run()
    };
    let refused = edit(invalid);
    assert_eq!(refused.code, 1, "{}", refused.describe());
    assert_eq!(refused.outcome(), "refused", "{}", refused.describe());
    assert!(refused.answer()["reason"].as_str().is_some_and(|r| r.contains("would not parse")),
        "{}", refused.describe());
    assert_eq!(s.read(path), original, "{}", refused.describe());

    let written = edit(new);
    assert_eq!(written.code, 0, "{}", written.describe());
    assert_eq!(written.outcome(), "written", "{}", written.describe());
    assert!(written.answer().get("reason").is_none(), "{}", written.describe());
    assert_eq!(s.read(path), expected, "{}", written.describe());
    assert_eq!(written.new_hash(0), sha256_hex(expected), "{}", written.describe());
}

#[test]
#[ignore]
fn parity_edit_swift() {
    let item = Item::with_ting("PARITY-edit-swift", "edit checks Swift syntax and changes only target");
    if !item.runs() {
        return;
    }
    check_edit(
        Scratch::new("edit-swift"), "Sources/lib.swift",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n\
          func target() -> Int {\n    return 2\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
        "func target() -> Int {\n    return 2\n}",
        "func target() -> Int {\n    return (2\n}",
        "func target() -> Int {\n    return 20\n}",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n\
          func target() -> Int {\n    return 20\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_edit_typescript() {
    let item = Item::with_ting("PARITY-edit-typescript", "edit checks TypeScript syntax and keeps export");
    if !item.runs() {
        return;
    }
    check_edit(
        Scratch::new("edit-ts"), "src/lib.ts",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n\
          export function target(): number {\n    return 2;\n}\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
        "function target(): number {\n    return 2;\n}",
        "function target(): number {\n    return (2;\n}",
        "function target(): number {\n    return 20;\n}",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n\
          export function target(): number {\n    return 20;\n}\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
    );
}

#[test]
#[ignore]
fn parity_edit_go() {
    let item = Item::with_ting("PARITY-edit-go", "edit checks Go syntax and changes only target");
    if !item.runs() {
        return;
    }
    check_edit(
        Scratch::new("edit-go"), "sample.go",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
          func target() int {\n\treturn 2\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
        "func target() int {\n\treturn 2\n}",
        "func target() int {\n\treturn 2 +\n}",
        "func target() int {\n\treturn 20\n}",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
          func target() int {\n\treturn 20\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}
