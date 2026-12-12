use super::known_name::known_name;
use super::language::Language::{Python, Rust};

#[test]
fn known_name_rows() {
    for (label, language, name, macro_call, expected) in [
        ("rust path", Rust, "crate", false, true),
        ("rust keyword", Rust, "move", false, true),
        ("integer", Rust, "i128", false, true),
        ("float", Rust, "f64", false, true),
        ("prelude variant", Rust, "Some", false, true),
        ("prelude trait", Rust, "ExactSizeIterator", false, true),
        ("2021 prelude", Rust, "FromIterator", false, true),
        ("prelude vector", Rust, "Vec", false, true),
        ("not a macro", Rust, "Vec", true, false),
        ("format macro", Rust, "format", true, true),
        ("bare format", Rust, "format", false, false),
        ("call site line", Rust, "line", true, false),
        ("include macro", Rust, "include_str", true, true),
        ("unstable macro", Rust, "assert_matches", true, false),
        ("standard module", Rust, "core", false, true),
        ("assertion macro", Rust, "assert_ne", true, true),
        ("debug macro", Rust, "dbg", true, true),
        ("receiver", Rust, "self", false, false),
        ("parent", Rust, "super", false, false),
        ("receiver type", Rust, "Self", false, false),
        ("user function", Rust, "estimate", false, false),
        ("python only", Rust, "len", false, false),
        ("python boolean", Python, "False", false, true),
        ("python keyword", Python, "nonlocal", false, true),
        ("builtin function", Python, "len", false, true),
        ("file opener", Python, "open", false, true),
        ("file exception", Python, "FileNotFoundError", false, true),
        ("builtin class", Python, "super", false, true),
        ("exception", Python, "ValueError", false, true),
        ("constant", Python, "Ellipsis", false, true),
        ("module name", Python, "__name__", false, false),
        ("instance", Python, "self", false, false),
        ("rust only", Python, "Some", false, false),
        ("user type", Python, "MyError", false, false),
    ] {
        assert_eq!(known_name(name, macro_call, language), expected, "{label}");
    }
}
