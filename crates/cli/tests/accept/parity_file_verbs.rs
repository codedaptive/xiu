use crate::support::{ccxiu, sha256_hex, Item, Run, Scratch, TingIndex};

struct Fixture {
    path: &'static str,
    original: &'static str,
    old: &'static str,
    new: &'static str,
    edited: &'static str,
    invalid_new: &'static str,
    content: &'static str,
}

const PY: Fixture = Fixture {
    path: "pkg/lib.py",
    original: "def keep_before():\n    return 1\n\n\n\
        def target(value):\n    total = value + 2\n    return total\n\n\n\
        def keep_after():\n    return 3\n",
    old: "    total = value + 2\n",
    new: "    total = value + 20\n",
    edited: "def keep_before():\n    return 1\n\n\n\
        def target(value):\n    total = value + 20\n    return total\n\n\n\
        def keep_after():\n    return 3\n",
    invalid_new: "    total = = value\n",
    content: "def target(value):\n    doubled = value * 2\n    return doubled\n\n\n\
        def added():\n    return 4\n",
};
const PY_INVALID_CONTENT: &str = "def target(value):\n    doubled = value * 2\n    return doubled\n\n\n\
    def added():\n    return = 4\n";

const SWIFT: Fixture = Fixture {
    path: "Sources/lib.swift",
    original: "func keepBefore() -> Int {\n    return 1\n}\n\n\
        func target(value: Int) -> Int {\n    let total = value + 2\n    return total\n}\n\n\
        func keepAfter() -> Int {\n    return 3\n}\n",
    old: "    let total = value + 2\n",
    new: "    let total = value + 20\n",
    edited: "func keepBefore() -> Int {\n    return 1\n}\n\n\
        func target(value: Int) -> Int {\n    let total = value + 20\n    return total\n}\n\n\
        func keepAfter() -> Int {\n    return 3\n}\n",
    invalid_new: "    let total = = value\n",
    content: "func target(value: Int) -> Int {\n    let doubled = value * 2\n    return doubled\n}\n\n\
        func added() -> Int {\n    return 4\n}\n",
};
const SWIFT_INVALID_CONTENT: &str = "func target(value: Int) -> Int {\n    let doubled = value * 2\n    return doubled\n}\n\n\
    func added() -> Int {\n    let four = = 4\n}\n";

const TS: Fixture = Fixture {
    path: "src/lib.ts",
    original: "export function keepBefore(): number {\n    return 1;\n}\n\n\
        export function target(value: number): number {\n    const total = value + 2;\n    return total;\n}\n\n\
        export function keepAfter(): number {\n    return 3;\n}\n",
    old: "    const total = value + 2;\n",
    new: "    const total = value + 20;\n",
    edited: "export function keepBefore(): number {\n    return 1;\n}\n\n\
        export function target(value: number): number {\n    const total = value + 20;\n    return total;\n}\n\n\
        export function keepAfter(): number {\n    return 3;\n}\n",
    invalid_new: "    const total = = value;\n",
    content: "export function target(value: number): number {\n    const doubled = value * 2;\n    return doubled;\n}\n\n\
        export function added(): number {\n    return 4;\n}\n",
};
const TS_INVALID_CONTENT: &str = "export function target(value: number): number {\n    const doubled = value * 2;\n    return doubled;\n}\n\n\
    export function added(): number {\n    return = 4;\n}\n";

const GO: Fixture = Fixture {
    path: "sample.go",
    original: "package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
        func target(value int) int {\n\ttotal := value + 2\n\treturn total\n}\n\n\
        func keepAfter() int {\n\treturn 3\n}\n",
    old: "\ttotal := value + 2\n",
    new: "\ttotal := value + 20\n",
    edited: "package sample\n\nfunc keepBefore() int {\n\treturn 1\n}\n\n\
        func target(value int) int {\n\ttotal := value + 20\n\treturn total\n}\n\n\
        func keepAfter() int {\n\treturn 3\n}\n",
    invalid_new: "\ttotal := = value\n",
    content: "package sample\n\nfunc target(value int) int {\n\tdoubled := value * 2\n\treturn doubled\n}\n\n\
        func added() int {\n\treturn 4\n}\n",
};
const GO_INVALID_CONTENT: &str = "package sample\n\nfunc target(value int) int {\n\tdoubled := value * 2\n\treturn doubled\n}\n\n\
    func added() int {\n\treturn = 4\n}\n";

fn indexed(name: &str, f: &Fixture) -> TingIndex {
    let s = Scratch::new(name);
    s.write(f.path, f.original.as_bytes());
    TingIndex::init(s)
}

fn edit_file(s: &Scratch, f: &Fixture, new: &str) -> Run {
    ccxiu(s, "edit-file").positional(f.path).arg("old_string", f.old).arg("new_string", new).run()
}

fn write(s: &Scratch, f: &Fixture, content: &str) -> Run {
    let base_hash = sha256_hex(f.original.as_bytes());
    ccxiu(s, "write").positional(f.path).arg("content", content).arg("base_hash", &base_hash).run()
}

fn assert_written(s: &Scratch, f: &Fixture, run: &Run, expected: &str) {
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert!(run.answer().get("reason").is_none(), "{}", run.describe());
    assert_eq!(s.read(f.path), expected.as_bytes(), "{}", run.describe());
    assert_eq!(run.new_hash(0), sha256_hex(expected.as_bytes()), "{}", run.describe());
}

fn assert_refused(s: &Scratch, f: &Fixture, run: &Run, place: &str) {
    assert_eq!(run.code, 1, "{}", run.describe());
    assert_eq!(run.outcome(), "refused", "{}", run.describe());
    let token = format!("would not parse: {place} (");
    assert!(run.answer()["reason"].as_str().is_some_and(|r| r.contains(&token)), "{}", run.describe());
    assert_eq!(s.read(f.path), f.original.as_bytes(), "{}", run.describe());
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_py_written() {
    let item = Item::with_ting("PARITY-edit-file-py-written", "edit-file writes valid Python and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-py-written", &PY);
    assert_written(&s, &PY, &edit_file(&s, &PY, PY.new), PY.edited);
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_py_refused() {
    let item = Item::with_ting("PARITY-edit-file-py-refused", "edit-file refuses Python that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-py-refused", &PY);
    assert_refused(&s, &PY, &edit_file(&s, &PY, PY.invalid_new), "line 6, column 12");
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_swift_written() {
    let item = Item::with_ting("PARITY-edit-file-swift-written", "edit-file writes valid Swift and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-swift-written", &SWIFT);
    assert_written(&s, &SWIFT, &edit_file(&s, &SWIFT, SWIFT.new), SWIFT.edited);
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_swift_refused() {
    let item = Item::with_ting("PARITY-edit-file-swift-refused", "edit-file refuses Swift that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-swift-refused", &SWIFT);
    assert_refused(&s, &SWIFT, &edit_file(&s, &SWIFT, SWIFT.invalid_new), "line 6, column 18");
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_ts_written() {
    let item = Item::with_ting("PARITY-edit-file-ts-written", "edit-file writes valid TypeScript and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-ts-written", &TS);
    assert_written(&s, &TS, &edit_file(&s, &TS, TS.new), TS.edited);
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_ts_refused() {
    let item = Item::with_ting("PARITY-edit-file-ts-refused", "edit-file refuses TypeScript that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-ts-refused", &TS);
    assert_refused(&s, &TS, &edit_file(&s, &TS, TS.invalid_new), "line 6, column 16");
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_go_written() {
    let item = Item::with_ting("PARITY-edit-file-go-written", "edit-file writes valid Go and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-go-written", &GO);
    assert_written(&s, &GO, &edit_file(&s, &GO, GO.new), GO.edited);
}

#[test]
#[ignore]
fn parity_file_verbs_edit_file_go_refused() {
    let item = Item::with_ting("PARITY-edit-file-go-refused", "edit-file refuses Go that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("edit-file-go-refused", &GO);
    assert_refused(&s, &GO, &edit_file(&s, &GO, GO.invalid_new), "line 8, column 10");
}

#[test]
#[ignore]
fn parity_file_verbs_write_py_written() {
    let item = Item::with_ting("PARITY-write-py-written", "write writes valid Python and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("write-py-written", &PY);
    assert_written(&s, &PY, &write(&s, &PY, PY.content), PY.content);
}

#[test]
#[ignore]
fn parity_file_verbs_write_py_refused() {
    let item = Item::with_ting("PARITY-write-py-refused", "write refuses Python that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("write-py-refused", &PY);
    assert_refused(&s, &PY, &write(&s, &PY, PY_INVALID_CONTENT), "line 7, column 11");
}

#[test]
#[ignore]
fn parity_file_verbs_write_swift_written() {
    let item = Item::with_ting("PARITY-write-swift-written", "write writes valid Swift and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("write-swift-written", &SWIFT);
    assert_written(&s, &SWIFT, &write(&s, &SWIFT, SWIFT.content), SWIFT.content);
}

#[test]
#[ignore]
fn parity_file_verbs_write_swift_refused() {
    let item = Item::with_ting("PARITY-write-swift-refused", "write refuses Swift that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("write-swift-refused", &SWIFT);
    assert_refused(&s, &SWIFT, &write(&s, &SWIFT, SWIFT_INVALID_CONTENT), "line 7, column 17");
}

#[test]
#[ignore]
fn parity_file_verbs_write_ts_written() {
    let item = Item::with_ting("PARITY-write-ts-written", "write writes valid TypeScript and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("write-ts-written", &TS);
    assert_written(&s, &TS, &write(&s, &TS, TS.content), TS.content);
}

#[test]
#[ignore]
fn parity_file_verbs_write_ts_refused() {
    let item = Item::with_ting("PARITY-write-ts-refused", "write refuses TypeScript that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("write-ts-refused", &TS);
    assert_refused(&s, &TS, &write(&s, &TS, TS_INVALID_CONTENT), "line 7, column 11");
}

#[test]
#[ignore]
fn parity_file_verbs_write_go_written() {
    let item = Item::with_ting("PARITY-write-go-written", "write writes valid Go and returns the new hash");
    if !item.runs() {
        return;
    }
    let s = indexed("write-go-written", &GO);
    assert_written(&s, &GO, &write(&s, &GO, GO.content), GO.content);
}

#[test]
#[ignore]
fn parity_file_verbs_write_go_refused() {
    let item = Item::with_ting("PARITY-write-go-refused", "write refuses Go that would not parse at the parser's line and column");
    if !item.runs() {
        return;
    }
    let s = indexed("write-go-refused", &GO);
    assert_refused(&s, &GO, &write(&s, &GO, GO_INVALID_CONTENT), "line 9, column 8");
}
