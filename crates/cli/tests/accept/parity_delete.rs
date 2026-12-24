use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};
use serde_json::json;

fn deleted(s: Scratch, path: &str, original: &[u8], name: &str, expected: &[u8]) {
    s.write(path, original);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "delete").positional(name).run();
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(run.answer()["removed"], json!([format!("{path}::{name}")]), "{}", run.describe());
    assert_eq!(s.read(path), expected, "{}", run.describe());
}

fn refused(s: Scratch, path: &str, original: &[u8], name: &str) -> Run {
    s.write(path, original);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "delete").positional(name).run();
    assert_eq!(run.code, 1, "{}", run.describe());
    assert_eq!(run.outcome(), "refused", "{}", run.describe());
    assert_eq!(s.read(path), original, "{}", run.describe());
    run
}

#[test]
#[ignore]
fn parity_delete_swift() {
    let item = Item::with_ting("PARITY-delete-swift", "delete removes only the Swift function lines");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-swift"), "Sources/lib.swift",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n\
          func target() -> Int {\n    return 2\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
        "target", b"func keepBefore() -> Int {\n    return 1\n}\n\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript() {
    let item = Item::with_ting("PARITY-delete-typescript", "delete removes the TypeScript function including export");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-ts"), "src/lib.ts",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n\
          export function target(): number {\n    return 2;\n}\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
        "target", b"export function keepBefore(): number {\n    return 1;\n}\n\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_go() {
    let item = Item::with_ting("PARITY-delete-go", "delete removes only the Go function lines");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-go"), "sample.go",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
          func target() int {\n\treturn 2\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
        "target", b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_swift_doc() {
    let item = Item::with_ting("PARITY-delete-swift-doc", "delete removes the Swift doc line with the function");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-swift-doc"), "Sources/lib.swift",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n/// Doc line.\n\
          func target() -> Int {\n    return 2\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
        "target", b"func keepBefore() -> Int {\n    return 1\n}\n\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_swift_comment() {
    let item = Item::with_ting("PARITY-delete-swift-comment", "delete refuses a Swift doc line parted from the function by a comment");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-swift-comment"), "Sources/lib.swift",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n/// Doc line.\n// note\n\
          func target() -> Int {\n    return 2\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
        "target",
    );
    assert_eq!(run.answer()["reason"], "Sources/lib.swift:5: an attribute, decorator or doc line parted from the symbol",
        "{}", run.describe());
}

#[test]
#[ignore]
fn parity_delete_typescript_doc() {
    let item = Item::with_ting("PARITY-delete-typescript-doc", "delete removes the TypeScript doc block with the function");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-ts-doc"), "src/lib.ts",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n/** Doc. */\n\
          export function target(): number {\n    return 2;\n}\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
        "target", b"export function keepBefore(): number {\n    return 1;\n}\n\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript_comment() {
    let item = Item::with_ting("PARITY-delete-typescript-comment", "delete refuses a TypeScript doc block parted from the function by a comment");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-ts-comment"), "src/lib.ts",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n/** Doc. */\n// note\n\
          export function target(): number {\n    return 2;\n}\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
        "target",
    );
    assert_eq!(run.answer()["reason"], "src/lib.ts:5: an attribute, decorator or doc line parted from the symbol",
        "{}", run.describe());
}

#[test]
#[ignore]
fn parity_delete_go_comment() {
    let item = Item::with_ting("PARITY-delete-go-comment", "delete removes the Go doc comment with the function");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-go-comment"), "sample.go",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n// target returns two.\n\
          func target() int {\n\treturn 2\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
        "target", b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_go_parted_comment() {
    let item = Item::with_ting("PARITY-delete-go-parted-comment", "delete keeps a Go comment parted from the function by a blank line");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-go-parted-comment"), "sample.go",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n// about.\n\n\
          func target() int {\n\treturn 2\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
        "target", b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n// about.\n\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript_decorator() {
    let item = Item::with_ting("PARITY-delete-typescript-decorator", "delete removes the decorator with the exported TypeScript class");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-ts-class-decorator"), "src/lib.ts",
        b"function sealed(c: Function) {}\n\n@sealed\nexport class Target {\n    value = 2;\n}\n", "Target",
        b"function sealed(c: Function) {}\n\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript_bracket() {
    let item = Item::with_ting("PARITY-delete-typescript-bracket", "delete keeps the TypeScript array expression above the function");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-ts-bracket"), "src/lib.ts",
        b"[1, 2].forEach((n) => n);\nfunction target(): number {\n    return 2;\n}\n", "target",
        b"[1, 2].forEach((n) => n);\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript_bracket_close() {
    let item = Item::with_ting("PARITY-delete-typescript-bracket-close", "delete refuses after a TypeScript closing bracket");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-ts-bracket-close"), "src/lib.ts",
        b"const list = [\n    1,\n    2,\n]\nfunction target(): number {\n    return 2;\n}\n", "target",
    );
    assert_eq!(run.answer()["reason"], "src/lib.ts:4: the last line of an attribute or decorator over several lines",
        "{}", run.describe());
}

#[test]
#[ignore]
fn parity_delete_go_import() {
    let item = Item::with_ting("PARITY-delete-go-import", "delete keeps the Go import group above the function");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-go-import"), "sample.go",
        b"package sample\n\nimport (\n\t\"fmt\"\n)\n\nfunc target() {\n\tfmt.Println(2)\n}\n", "target",
        b"package sample\n\nimport (\n\t\"fmt\"\n)\n\n",
    );
}

#[test]
#[ignore]
fn parity_delete_swift_objc_dynamic() {
    let item = Item::with_ting("PARITY-delete-swift-objc-dynamic", "delete refuses incomplete Swift dynamic dispatch results");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-swift-objc"), "Sources/lib.swift",
        b"import Foundation\n\nclass Box: NSObject {\n    func keep() -> Int {\n        return 1\n    }\n\
          \n    @objc\n    func target() -> Int {\n        return 2\n    }\n}\n", "target",
    );
    assert!(run.answer()["reason"].as_str().is_some_and(|reason| {
        reason.contains("incomplete") && reason.contains("dynamic")
    }), "{}", run.describe());
}
