use crate::support::{ccxiu, check, python_fixture, rust_fixture, Item, Scratch, TingIndex};

#[test]
#[ignore]
fn a19_move_rust() {
    let item = Item::with_ting("A19", "move rewrites Rust imports and the project builds");
    if !item.runs() { return; }
    let s = Scratch::new("a19-move-rust");
    rust_fixture(&s, true);
    let s = TingIndex::init(s);
    let result = ccxiu(&s, "move").positional("get").positional("src/target.rs").run();
    assert_eq!(result.code, 0, "{}", result.describe());
    assert_eq!(s.read("src/consumer.rs"), b"use crate::target::get;\n\n#[test]\nfn works() { assert_eq!(get(), 2); }\n");
    assert_eq!(s.read("src/consumer2.rs"), b"use crate::target::get;\n\npub fn result() -> i32 { get() }\n");
    check(&s, &["cargo", "check", "--offline"]);
    check(&s, &["cargo", "test", "--offline"]);
}

#[test]
#[ignore]
fn a19_move_python() {
    let item = Item::with_ting("A19", "move rewrites Python imports and the project builds");
    if !item.runs() { return; }
    let s = Scratch::new("a19-move-python");
    python_fixture(&s, true);
    let s = TingIndex::init(s);
    let result = ccxiu(&s, "move").positional("get").positional("target.py").run();
    assert_eq!(result.code, 0, "{}", result.describe());
    assert_eq!(s.read("test_consumer.py"), b"from target import get\n\ndef test_get():\n    assert get() == 2\n");
    assert_eq!(s.read("consumer2.py"), b"from target import get\n\nresult = get()\n");
    check(&s, &["python3", "-m", "py_compile", "source.py", "target.py", "test_consumer.py", "consumer2.py"]);
    check(&s, &["python3", "-c", "import test_consumer, consumer2; test_consumer.test_get(); assert consumer2.result == 2"]);
}
