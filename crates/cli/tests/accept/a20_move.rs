use crate::a19_move::{check, probe, python_fixture, rust_fixture};
use crate::support::{ccxiu, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn a20_move_rust_new_file() {
    let item = Item::with_ting("A20", "move creates a Rust module and its parent declaration");
    if !item.runs() { return; }
    let s = Scratch::new("a20-move-rust");
    rust_fixture(&s, false);
    let s = TingIndex::init(s);
    probe(&s, "src/source.rs", "src/target.rs", "src/consumer.rs", "rust");
    let result = ccxiu(&s, "move").positional("get").positional("src/target.rs").run();
    assert_eq!(result.code, 0, "{}", result.describe());
    assert_eq!(s.read("src/target.rs"), b"use std::cmp::max;\n\npub fn get() -> i32 { max(1, 2) }\n");
    assert_eq!(s.read("src/lib.rs"), b"pub mod source;\npub mod consumer;\npub mod consumer2;\npub(crate) mod target;\n");
    check(&s, &["cargo", "check", "--offline"]);
    check(&s, &["cargo", "test", "--offline"]);
}

#[test]
#[ignore]
fn a20_move_python_new_file() {
    let item = Item::with_ting("A20", "move creates a Python module and its package initializer");
    if !item.runs() { return; }
    let s = Scratch::new("a20-move-python");
    python_fixture(&s, false);
    s.write("pkg/placeholder.txt", b"");
    s.write("sibling/__init__.py", b"");
    let s = TingIndex::init(s);
    probe(&s, "source.py", "pkg/target.py", "test_consumer.py", "python");
    let result = ccxiu(&s, "move").positional("get").positional("pkg/target.py").run();
    assert_eq!(result.code, 0, "{}", result.describe());
    assert_eq!(s.read("pkg/target.py"), b"from math import sqrt\n\ndef get():\n    return sqrt(4)\n");
    assert_eq!(s.read("pkg/__init__.py"), b"");
    assert_eq!(s.read("test_consumer.py"), b"from pkg.target import get\n\ndef test_get():\n    assert get() == 2\n");
    assert_eq!(s.read("consumer2.py"), b"from pkg.target import get\n\nresult = get()\n");
    check(&s, &["python3", "-m", "py_compile", "source.py", "pkg/target.py", "pkg/__init__.py", "test_consumer.py", "consumer2.py"]);
    check(&s, &["python3", "-c", "import test_consumer, consumer2; test_consumer.test_get(); assert consumer2.result == 2"]);
}
