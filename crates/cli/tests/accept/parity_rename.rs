use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};
use serde_json::json;

fn rename(s: &Scratch, file: &str, line: usize, column: usize) -> Run {
    let run = ccxiu(s, "rename").positional("fetchUser").positional("loadUser").run();
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(run.answer()["unverified"], json!([{"file": file, "line": line, "column": column}]),
        "{}", run.describe());
    run
}

#[test]
#[ignore]
fn parity_rename_swift() {
    let item = Item::with_ting("PARITY-rename-swift", "rename updates the Swift caller in the same file only");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("rename-swift-samefile");
    let other = b"func other() -> Int {\n    return fetchUser()\n}\n";
    s.write("Sources/a.swift", b"func fetchUser() -> Int {\n    return 1\n}\n\n\
        func caller() -> Int {\n    return fetchUser()\n}\n");
    s.write("Sources/b.swift", other);
    let s = TingIndex::init(s);

    let run = rename(&s, "Sources/b.swift", 2, 11);
    let expected = b"func loadUser() -> Int {\n    return 1\n}\n\n\
        func caller() -> Int {\n    return loadUser()\n}\n";
    assert_eq!(s.read("Sources/a.swift"), expected, "{}", run.describe());
    assert_eq!(s.read("Sources/b.swift"), other, "{}", run.describe());
}

#[test]
#[ignore]
fn parity_rename_typescript() {
    let item = Item::with_ting("PARITY-rename-typescript", "rename updates the TypeScript import and its use");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("rename-ts");
    let other = b"export function other(): number {\n    return fetchUser();\n}\n";
    s.write("src/a.ts", b"export function fetchUser(): number {\n    return 1;\n}\n");
    s.write("src/b.ts", b"import { fetchUser } from \"./a\";\n\n\
        export function caller(): number {\n    return fetchUser();\n}\n");
    s.write("src/c.ts", other);
    let s = TingIndex::init(s);

    let run = rename(&s, "src/c.ts", 2, 11);
    let definition = b"export function loadUser(): number {\n    return 1;\n}\n";
    let caller = b"import { loadUser } from \"./a\";\n\n\
        export function caller(): number {\n    return loadUser();\n}\n";
    assert_eq!(s.read("src/a.ts"), definition, "{}", run.describe());
    assert_eq!(s.read("src/b.ts"), caller, "{}", run.describe());
    assert_eq!(s.read("src/c.ts"), other, "{}", run.describe());
}

fn rename_typescript_dollar(id: &'static str, name: &str, new_name: &str, definition: &[u8], caller: &[u8]) {
    let item = Item::with_ting(id, "rename distinguishes TypeScript dollar identifiers");
    if !item.runs() {
        return;
    }
    let s = Scratch::new(id);
    s.write("src/a.ts", b"export function x() {}\nexport function $x() {}\n");
    s.write("src/b.ts", b"import { x, $x } from \"./a\";\nx();\n$x();\n");
    let s = TingIndex::init(s);
    let run = ccxiu(&s, "rename").positional(name).positional(new_name).run();
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(s.read("src/a.ts"), definition, "{}", run.describe());
    assert_eq!(s.read("src/b.ts"), caller, "{}", run.describe());
}

#[test]
#[ignore]
fn parity_rename_typescript_dollar_leaves() {
    rename_typescript_dollar("PARITY-rename-typescript-dollar", "x", "y",
        b"export function y() {}\nexport function $x() {}\n",
        b"import { y, $x } from \"./a\";\ny();\n$x();\n");
}

#[test]
#[ignore]
fn parity_rename_typescript_dollar_name() {
    rename_typescript_dollar("PARITY-rename-typescript-dollar-name", "$x", "$y",
        b"export function x() {}\nexport function $y() {}\n",
        b"import { x, $y } from \"./a\";\nx();\n$y();\n");
}

#[test]
#[ignore]
fn parity_rename_go() {
    let item = Item::with_ting("PARITY-rename-go", "rename updates the Go caller in the same file only");
    if !item.runs() {
        return;
    }
    let s = Scratch::new("rename-go-samefile");
    let other = b"package sample\n\nfunc other() int {\n\treturn fetchUser()\n}\n";
    s.write("a.go", b"package sample\n\nfunc fetchUser() int {\n\treturn 1\n}\n\n\
        func caller() int {\n\treturn fetchUser()\n}\n");
    s.write("b.go", other);
    let s = TingIndex::init(s);

    let run = rename(&s, "b.go", 4, 8);
    let expected = b"package sample\n\nfunc loadUser() int {\n\treturn 1\n}\n\n\
        func caller() int {\n\treturn loadUser()\n}\n";
    assert_eq!(s.read("a.go"), expected, "{}", run.describe());
    assert_eq!(s.read("b.go"), other, "{}", run.describe());
}
