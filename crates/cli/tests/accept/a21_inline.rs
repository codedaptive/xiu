use crate::a19_move::{check, lockfile};
use crate::support::{ccxiu, Item, Scratch, TingIndex};

fn inline(s: &Scratch, path: &str, definition: &str, delete: bool) -> String {
    let call = ccxiu(s, "inline").positional("bump");
    let result = if delete { call.flag("--delete") } else { call }.run();
    assert_eq!(result.code, 0, "{}", result.describe());
    let source = String::from_utf8(s.read(path)).unwrap();
    assert_eq!(source.contains(definition), !delete, "{source}");
    assert!(!source.replace(definition, "").contains("bump"), "{source}");
    source
}

#[test]
#[ignore]
fn a21_inline_rust() {
    for (delete, title) in [(false, "inline Rust"), (true, "inline Rust with --delete")] {
        let item = Item::with_ting("A21", title);
        if !item.runs() { continue; }
        let s = Scratch::new("a21-inline-rust");
        s.write("Cargo.toml", b"[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
        let definition = "pub fn bump(x: i32) -> i32 { x + 1 }";
        s.write("src/lib.rs", format!("{definition}\n\n\
            pub fn first(n: i32) -> i32 {{ 2 * bump(n) }}\n\
            pub fn second() -> i32 {{ 3 * bump(4) }}\n\
            #[test]\nfn works() {{ assert_eq!(first(2), 6); assert_eq!(second(), 15); }}\n").as_bytes());
        lockfile(&s);
        let s = TingIndex::init(s);
        let source = inline(&s, "src/lib.rs", definition, delete);
        assert!(source.contains("2 * (n + 1)"), "{source}");
        assert!(source.contains("3 * (4 + 1)"), "{source}");
        check(&s, &["cargo", "check", "--offline"]);
        check(&s, &["cargo", "test", "--offline"]);
    }
}

#[test]
#[ignore]
fn a21_inline_python() {
    for (delete, title) in [(false, "inline Python"), (true, "inline Python with --delete")] {
        let item = Item::with_ting("A21", title);
        if !item.runs() { continue; }
        let s = Scratch::new("a21-inline-python");
        let definition = "def bump(x):\n    return x + 1";
        s.write("sample.py", format!("{definition}\n\n\
            def first(n):\n    return 2 * bump(n)\n\n\
            def second():\n    return 3 * bump(4)\n\n\
            def test_calls():\n    assert first(2) == 6\n    assert second() == 15\n").as_bytes());
        let s = TingIndex::init(s);
        let source = inline(&s, "sample.py", definition, delete);
        assert!(source.contains("2 * (n + 1)"), "{source}");
        assert!(source.contains("3 * (4 + 1)"), "{source}");
        check(&s, &["python3", "-m", "py_compile", "sample.py"]);
        check(&s, &["python3", "-c", "import sample; sample.test_calls()"]);
    }
}
