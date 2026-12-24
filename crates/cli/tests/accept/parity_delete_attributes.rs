use crate::support::{ccxiu, Item, Scratch, TingIndex};

const SW: &str = "func keepBefore() -> Int {\n    return 1\n}\n\n\
    func target() -> Int {\n    return 2\n}\n\n\
    func keepAfter() -> Int {\n    return 3\n}\n";
const SW_AFTER: &[u8] = b"func keepBefore() -> Int {\n    return 1\n}\n\n\n\
    func keepAfter() -> Int {\n    return 3\n}\n";

fn deleted(s: Scratch, path: &str, original: &[u8], name: &str, id: &str, expected: &[u8]) {
    s.write(path, original);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "delete").positional(name).run();
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(run.answer()["removed"], serde_json::json!([id]), "{}", run.describe());
    assert_eq!(s.read(path), expected, "{}", run.describe());
}

#[test]
#[ignore]
fn parity_delete_attr_swift_available() {
    let item = Item::with_ting("PARITY-delete-swift-available", "delete removes @available with the Swift function");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-swift-available"), "Sources/lib.swift",
        SW.replace("func target", "@available(macOS 10.15, *)\nfunc target").as_bytes(),
        "target", "Sources/lib.swift::target", SW_AFTER,
    );
}

#[test]
#[ignore]
fn parity_delete_attr_swift_discardable() {
    for (label, title, replacement) in [
        ("PARITY-delete-swift-discardable-blank", "delete removes @discardableResult across a blank line",
            "@discardableResult\n\nfunc target"),
        ("PARITY-delete-swift-discardable-note", "delete removes @discardableResult and the intervening comment",
            "@discardableResult\n// note\nfunc target"),
    ] {
        let item = Item::with_ting(label, title);
        if !item.runs() {
            continue;
        }
        deleted(
            Scratch::new(label), "Sources/lib.swift", SW.replace("func target", replacement).as_bytes(),
            "target", "Sources/lib.swift::target", SW_AFTER,
        );
    }
}

#[test]
#[ignore]
fn parity_delete_attr_typescript_sealed() {
    let item = Item::with_ting("PARITY-delete-typescript-sealed", "delete removes @sealed with the TypeScript class");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-ts-sealed"), "src/lib.ts",
        b"function sealed(c: Function) {}\n\n@sealed\nclass Target {\n    value = 2;\n}\n",
        "Target", "src/lib.ts::Target", b"function sealed(c: Function) {}\n\n",
    );
}
