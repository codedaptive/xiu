use crate::support::{ccxiu, Item, Run, Scratch, TingIndex};
use serde_json::json;

fn apply(s: &Scratch) -> Run {
    ccxiu(s, "delete").positional("root").arg("cascade", "apply").run()
}

fn removed(s: Scratch, path: &str, original: &[u8], ids: [&str; 3], expected: &[u8]) {
    s.write(path, original);
    let s = TingIndex::init(s);
    let run = apply(&s);
    assert_eq!(run.code, 0, "{}", run.describe());
    assert_eq!(run.outcome(), "written", "{}", run.describe());
    assert_eq!(run.answer()["removed"], json!(ids), "{}", run.describe());
    assert_eq!(s.read(path), expected, "{}", run.describe());
}

fn reached(s: Scratch, files: [(&str, &[u8]); 2], reason: &str) -> Run {
    for (path, bytes) in files {
        s.write(path, bytes);
    }
    let s = TingIndex::init(s);
    let run = apply(&s);
    assert_eq!(run.code, 1, "{}", run.describe());
    assert_eq!(run.outcome(), "refused", "{}", run.describe());
    assert_eq!(run.answer()["reason"], reason, "{}", run.describe());
    for (path, bytes) in files {
        assert_eq!(s.read(path), bytes, "{}", run.describe());
    }
    run
}

#[test]
#[ignore]
fn parity_cascade_swift() {
    let item = Item::with_ting("PARITY-cascade-swift", "delete removes the Swift chain up to a shared callee");
    if !item.runs() {
        return;
    }
    removed(
        Scratch::new("cascade-swift"), "chain.swift",
        b"func root() { middle() }\nfunc middle() { leaf() }\nfunc leaf() { shared() }\n\
          func shared() {}\nfunc keep() { shared() }\n",
        ["chain.swift::root", "chain.swift::middle", "chain.swift::leaf"],
        b"func shared() {}\nfunc keep() { shared() }\n",
    );
}

#[test]
#[ignore]
fn parity_cascade_typescript() {
    let item = Item::with_ting("PARITY-cascade-typescript", "delete removes the TypeScript chain up to a shared callee");
    if !item.runs() {
        return;
    }
    removed(
        Scratch::new("cascade-ts"), "chain.ts",
        b"function root() { middle(); }\nfunction middle() { leaf(); }\nfunction leaf() { shared(); }\n\
          function shared() {}\nfunction keep() { shared(); }\n",
        ["chain.ts::root", "chain.ts::middle", "chain.ts::leaf"],
        b"function shared() {}\nfunction keep() { shared(); }\n",
    );
}

#[test]
#[ignore]
fn parity_cascade_go() {
    let item = Item::with_ting("PARITY-cascade-go", "delete removes the Go chain up to a shared callee");
    if !item.runs() {
        return;
    }
    removed(
        Scratch::new("cascade-go"), "chain.go",
        b"package sample\n\nfunc root() { middle() }\nfunc middle() { leaf() }\nfunc leaf() { shared() }\n\
          func shared() {}\nfunc keep() { shared() }\n",
        ["chain.go::root", "chain.go::middle", "chain.go::leaf"],
        b"package sample\n\nfunc shared() {}\nfunc keep() { shared() }\n",
    );
}

#[test]
#[ignore]
fn parity_cascade_swift_reached() {
    let item = Item::with_ting("PARITY-cascade-swift-reached", "refused: still reached by a Swift caller in another file, listed unverified");
    if !item.runs() {
        return;
    }
    let run = reached(Scratch::new("cascade-swift-reached"), [
        ("Sources/a.swift", b"func root() -> Int { return 1 }\n"),
        ("Sources/b.swift", b"func caller() -> Int {\n    return root()\n}\n"),
    ], "it is still reached by Sources/b.swift::caller at Sources/b.swift:2");
    assert_eq!(run.answer()["unverified"], json!([{"file":"Sources/b.swift","line":2,"column":11}]),
        "{}", run.describe());
}

#[test]
#[ignore]
fn parity_cascade_typescript_reached() {
    let item = Item::with_ting("PARITY-cascade-typescript-reached", "refused: still reached by the TypeScript import, a file-level use");
    if !item.runs() {
        return;
    }
    reached(Scratch::new("cascade-ts-reached"), [
        ("src/a.ts", b"export function root(): number { return 1; }\n"),
        ("src/b.ts", b"import { root } from \"./a\";\nexport function caller(): number { return root(); }\n"),
    ], "it is still reached by a file-level use at src/b.ts:1");
}

#[test]
#[ignore]
fn parity_cascade_go_reached() {
    let item = Item::with_ting("PARITY-cascade-go-reached", "refused: still reached by a Go caller in another file, listed unverified");
    if !item.runs() {
        return;
    }
    let run = reached(Scratch::new("cascade-go-reached"), [
        ("a.go", b"package sample\n\nfunc root() int { return 1 }\n"),
        ("b.go", b"package sample\n\nfunc caller() int {\n\treturn root()\n}\n"),
    ], "it is still reached by b.go::caller at b.go:4");
    assert_eq!(run.answer()["unverified"], json!([{"file":"b.go","line":4,"column":8}]),
        "{}", run.describe());
}
