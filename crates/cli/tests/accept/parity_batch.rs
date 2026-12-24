use crate::support::{ccxiu, sha256_hex, Item, Scratch, TingIndex};
use serde_json::json;

fn atomic_edit(s: Scratch, path: &str, name: &str, before: &[u8], old: &str, new: &str, after: &[u8]) {
    let plain = b"old value\n";
    s.write(path, before);
    s.write("note.txt", plain);
    let s = TingIndex::init(s);
    let batch = |base: &[u8]| {
        let items = json!([
            {"op":"edit", "symbol":format!("{path}::{name}"), "old_source":old, "new_source":new},
            {"op":"edit_file", "path":"note.txt", "old_string":"old", "new_string":"new", "base_hash":sha256_hex(base)}
        ]);
        ccxiu(&s, "batch").arg("items", &items.to_string()).run()
    };

    let stale = batch(b"other bytes\n");
    assert_eq!(stale.code, 4, "{}", stale.describe());
    assert_eq!(stale.outcome(), "stale", "{}", stale.describe());
    assert_eq!(s.read(path), before, "{}", stale.describe());
    assert_eq!(s.read("note.txt"), plain, "{}", stale.describe());

    let written = batch(plain);
    assert_eq!(written.code, 0, "{}", written.describe());
    assert_eq!(written.outcome(), "written", "{}", written.describe());
    assert_eq!(s.read(path), after, "{}", written.describe());
    assert_eq!(s.read("note.txt"), b"new value\n", "{}", written.describe());
}

#[test]
#[ignore]
fn parity_batch_python() {
    let item = Item::with_ting("PARITY-batch-python", "batch writes the Python function and text file together or neither");
    if !item.runs() {
        return;
    }
    atomic_edit(
        Scratch::new("batch-python"), "game.py", "score",
        b"seed = 1\n\ndef score():\n    return 1\n\ntotal = score()\n",
        "def score():\n    return 1",
        "def score():\n    return 42",
        b"seed = 1\n\ndef score():\n    return 42\n\ntotal = score()\n",
    );
}

#[test]
#[ignore]
fn parity_batch_swift() {
    let item = Item::with_ting("PARITY-batch-swift", "batch writes the Swift function and text file together or neither");
    if !item.runs() {
        return;
    }
    atomic_edit(
        Scratch::new("batch-swift"), "Sources/lib.swift", "target",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n\
          func target() -> Int {\n    return 2\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
        "func target() -> Int {\n    return 2\n}",
        "func target() -> Int {\n    return 42\n}",
        b"func keepBefore() -> Int {\n    return 1\n}\n\n\
          func target() -> Int {\n    return 42\n}\n\n\
          func keepAfter() -> Int {\n    return 3\n}\n",
    );
}

#[test]
#[ignore]
fn parity_batch_typescript() {
    let item = Item::with_ting("PARITY-batch-typescript", "batch writes the TypeScript function and text file together or neither");
    if !item.runs() {
        return;
    }
    atomic_edit(
        Scratch::new("batch-ts"), "src/lib.ts", "target",
        b"function keepBefore(): number {\n    return 1;\n}\n\n\
          function target(): number {\n    return 2;\n}\n\n\
          function keepAfter(): number {\n    return 3;\n}\n",
        "function target(): number {\n    return 2;\n}",
        "function target(): number {\n    return 42;\n}",
        b"function keepBefore(): number {\n    return 1;\n}\n\n\
          function target(): number {\n    return 42;\n}\n\n\
          function keepAfter(): number {\n    return 3;\n}\n",
    );
}

#[test]
#[ignore]
fn parity_batch_go() {
    let item = Item::with_ting("PARITY-batch-go", "batch writes the Go function and text file together or neither");
    if !item.runs() {
        return;
    }
    atomic_edit(
        Scratch::new("batch-go"), "sample.go", "target",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
          func target() int {\n\treturn 2\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
        "func target() int {\n\treturn 2\n}",
        "func target() int {\n\treturn 42\n}",
        b"package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
          func target() int {\n\treturn 42\n}\n\n\
          func keepAfter() int {\n\treturn 3\n}\n",
    );
}
