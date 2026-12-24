use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};
use serde_json::json;

fn deleted(s: Scratch, path: &str, original: &[u8], expected: &[u8]) {
    s.write(path, original);
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "delete").positional("target").run();
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(run.answer()["removed"], json!([format!("{path}::target")]), "{}", run.describe());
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
        b"func keepBefore() -> Int {\n    return 1\n}\n\n\n\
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
        b"export function keepBefore(): number {\n    return 1;\n}\n\n\n\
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
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_swift_comment() {
    let item = Item::with_ting("PARITY-delete-swift-comment", "delete keeps Swift comments above target");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-swift-comment"), "Sources/lib.swift",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n/// Doc line.\n// note\n\
          func target() -> Int {\n    return 2\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n/// Doc line.\n// note\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript_comment() {
    let item = Item::with_ting("PARITY-delete-typescript-comment", "delete keeps TypeScript comments above target");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-ts-comment"), "src/lib.ts",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n/** Doc. */\n// note\n\
          export function target(): number {\n    return 2;\n}\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
        b"export function keepBefore(): number {\n    return 1;\n}\n\n/** Doc. */\n// note\n\n\
          export function keepAfter(): number {\n    return 3;\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_go_comment() {
    let item = Item::with_ting("PARITY-delete-go-comment", "delete keeps the Go comment above target");
    if !item.runs() {
        return;
    }
    deleted(
        Scratch::new("del-go-comment"), "sample.go",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n// target returns two.\n\
          func target() int {\n\treturn 2\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n// target returns two.\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_delete_typescript_decorator() {
    let item = Item::with_ting("PARITY-delete-typescript-decorator", "delete refuses a decorated TypeScript class");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-ts-class-decorator"), "src/lib.ts",
        b"function sealed(c: Function) {}\n\n@sealed\nexport class Target {\n    value = 2;\n}\n", "Target",
    );
    assert_eq!(run.answer()["reason"], "src/lib.ts:3: an annotation or attribute Xiu does not read yet",
        "{}", run.describe());
}

#[test]
#[ignore]
fn parity_delete_typescript_bracket() {
    let item = Item::with_ting("PARITY-delete-typescript-bracket", "delete refuses after a TypeScript array expression");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-ts-bracket"), "src/lib.ts",
        b"[1, 2].forEach((n) => n);\nfunction target(): number {\n    return 2;\n}\n", "target",
    );
    assert_eq!(run.answer()["reason"], "src/lib.ts:1: an annotation or attribute Xiu does not read yet",
        "{}", run.describe());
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
    let item = Item::with_ting("PARITY-delete-go-import", "delete refuses after a Go import group");
    if !item.runs() {
        return;
    }
    let run = refused(
        Scratch::new("del-go-import"), "sample.go",
        b"package sample\n\nimport (\n\t\"fmt\"\n)\n\nfunc target() {\n\tfmt.Println(2)\n}\n", "target",
    );
    assert_eq!(run.answer()["reason"], "sample.go:5: the last line of an attribute or decorator over several lines",
        "{}", run.describe());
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
