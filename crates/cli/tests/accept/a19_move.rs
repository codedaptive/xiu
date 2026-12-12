use crate::support::{ccxiu, Item, Scratch, TingIndex};
use std::process::Command;

pub(super) fn probe(s: &Scratch, source: &str, target: &str, importer: &str, language: &str) {
    for (verb, operands) in [
        ("references", vec!["get"]),
        ("module-path", vec![source, language]),
        ("module-path", vec![target, language]),
        ("module-path", vec![importer, language]),
        ("imports", vec![source]),
        ("imports", vec![importer]),
    ] {
        let output = Command::new("ccting").args([verb, "--path"]).arg(s.repo()).arg("--json")
            .args(operands).env("HOME", s.home()).env("USERPROFILE", s.home())
            .env("XDG_CONFIG_HOME", s.home().join(".config"))
            .env("XDG_STATE_HOME", s.home().join(".local/state"))
            .env("XDG_DATA_HOME", s.home().join(".local/share"))
            .env("XDG_CACHE_HOME", s.home().join(".cache")).output().unwrap();
        assert!(output.status.success(), "{verb}: {}", String::from_utf8_lossy(&output.stderr));
        eprintln!("{verb}: {}", String::from_utf8_lossy(&output.stdout));
    }
}

pub(super) fn check(s: &Scratch, args: &[&str]) {
    let output = Command::new("ccjin").args(["run", "--"]).args(args).current_dir(s.repo())
        .env("CARGO_TARGET_DIR", s.empty_dir("cargo-target")).env("CARGO_NET_OFFLINE", "true")
        .output().unwrap();
    assert!(output.status.success(), "ccjin {args:?}: {} {}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

pub(super) fn rust_fixture(s: &Scratch, existing: bool) {
    s.write("Cargo.toml", b"[package]\nname = \"sample\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    s.write("src/lib.rs", if existing { b"pub mod source;\npub mod target;\npub mod consumer;\npub mod consumer2;\n" } else { b"pub mod source;\npub mod consumer;\npub mod consumer2;\n" });
    s.write("src/source.rs", b"use std::cmp::max;\n\npub fn get() -> i32 { max(1, 2) }\n");
    s.write("src/consumer.rs", b"use crate::source::get;\n\n#[test]\nfn works() { assert_eq!(get(), 2); }\n");
    s.write("src/consumer2.rs", b"use crate::source::get;\n\npub fn result() -> i32 { get() }\n");
    if existing { s.write("src/target.rs", b"pub fn other() {}\n"); }
}

pub(super) fn python_fixture(s: &Scratch, existing: bool) {
    s.write("source.py", b"from math import sqrt\n\ndef get():\n    return sqrt(4)\n");
    s.write("test_consumer.py", b"from source import get\n\ndef test_get():\n    assert get() == 2\n");
    s.write("consumer2.py", b"from source import get\n\nresult = get()\n");
    if existing { s.write("target.py", b"value = 1\n"); }
}

#[test]
#[ignore]
fn a19_move_rust() {
    let item = Item::with_ting("A19", "move rewrites Rust imports and the project builds");
    if !item.runs() { return; }
    let s = Scratch::new("a19-move-rust");
    rust_fixture(&s, true);
    let s = TingIndex::init(s);
    probe(&s, "src/source.rs", "src/target.rs", "src/consumer.rs", "rust");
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
    probe(&s, "source.py", "target.py", "test_consumer.py", "python");
    let result = ccxiu(&s, "move").positional("get").positional("target.py").run();
    assert_eq!(result.code, 0, "{}", result.describe());
    assert_eq!(s.read("test_consumer.py"), b"from target import get\n\ndef test_get():\n    assert get() == 2\n");
    assert_eq!(s.read("consumer2.py"), b"from target import get\n\nresult = get()\n");
    check(&s, &["python3", "-m", "py_compile", "source.py", "target.py", "test_consumer.py", "consumer2.py"]);
    check(&s, &["python3", "-c", "import test_consumer, consumer2; test_consumer.test_get(); assert consumer2.result == 2"]);
}
