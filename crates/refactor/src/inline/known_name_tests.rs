use super::known_name::known_name;
use super::language::Language::{Python, Rust};

#[test]
fn known_name_rows() {
    for (label, language, name, expected) in [
        ("rust path", Rust, "crate", true),
        ("rust keyword", Rust, "move", true),
        ("integer", Rust, "i128", true),
        ("float", Rust, "f64", true),
        ("prelude variant", Rust, "Some", true),
        ("prelude trait", Rust, "ExactSizeIterator", true),
        ("2021 prelude", Rust, "FromIterator", true),
        ("include macro", Rust, "include_str", true),
        ("unstable macro", Rust, "assert_matches", false),
        ("standard module", Rust, "core", true),
        ("assertion macro", Rust, "assert_ne", true),
        ("debug macro", Rust, "dbg", true),
        ("receiver", Rust, "self", false),
        ("parent", Rust, "super", false),
        ("receiver type", Rust, "Self", false),
        ("user function", Rust, "estimate", false),
        ("python only", Rust, "len", false),
        ("python boolean", Python, "False", true),
        ("python keyword", Python, "nonlocal", true),
        ("builtin function", Python, "len", true),
        ("file opener", Python, "open", true),
        ("file exception", Python, "FileNotFoundError", true),
        ("builtin class", Python, "super", true),
        ("exception", Python, "ValueError", true),
        ("constant", Python, "Ellipsis", true),
        ("instance", Python, "self", false),
        ("rust only", Python, "Some", false),
        ("user type", Python, "MyError", false),
    ] {
        assert_eq!(known_name(name, language), expected, "{label}");
    }
}
