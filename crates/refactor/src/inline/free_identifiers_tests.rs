// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};
use super::free_identifiers::free_identifiers;

#[test]
fn free_identifiers_rows() {
    for (label, language, text, expected) in [
        ("two uses", Rust, "x + x", Ok(vec![0..1, 4..5])),
        ("range", Rust, "0..n", Ok(vec![3..4; 1])),
        ("inclusive", Rust, "0..=n", Ok(vec![4..5; 1])),
        ("shorthand", Rust, "P { v }", Err("a struct field shorthand")),
        ("raw if", Rust, "r#if == P { v }", Err("a struct field shorthand")),
        ("turbofish shorthand", Rust, "W::<u8> { v }", Err("a struct field shorthand")),
        ("nested generic", Rust, "W<Vec<u8>> { v }", Err("a struct field shorthand")),
        ("flag", Rust, "if FLAG { a } else { b }", Ok(vec![0..2, 3..7, 10..11, 14..18, 21..22])),
        ("nested struct", Rust, "if test(P { v }) { a }", Err("a struct field shorthand")),
        ("later shorthand", Rust, "P { a: g(x, y), v, }", Err("a struct field shorthand")),
        ("branches", Rust, "if c { a } else { b }", Ok(vec![0..2, 3..4, 7..8, 11..15, 18..19])),
        ("path", Rust, "m::item(x)", Ok(vec![0..1, 8..9])),
        ("spaced path", Rust, "m ::\n  item", Ok(vec![0..1; 1])),
        ("method", Rust, "x .\tfoo(y)", Ok(vec![0..1, 8..9])),
        ("macro", Rust, "vec![x]", Ok(vec![0..3, 5..6])),
        ("comparison", Rust, "x!=y", Ok(vec![0..1, 3..4])),
        ("lifetime", Rust, "&'a T", Ok(vec![4..5; 1])),
        ("character", Rust, "'a' + b'x'", Ok(vec![])),
        ("hex char", Rust, r"'\u{ABCD}'", Ok(vec![])),
        ("raw bytes", Rust, "br#\"/* x */\"#", Ok(vec![])),
        ("numeric suffix", Rust, "1.5f32 + 1_u8", Ok(vec![])),
        ("hex", Rust, "0xff + n", Ok(vec![7..8; 1])),
        ("positional format", Rust, "\"{0} {}\"", Ok(vec![])),
        ("unicode names", Python, "é + 水", Ok(vec![0..2, 5..8])),
        ("attributes", Python, "a.b.c", Ok(vec![0..1; 1])),
        ("keyword", Python, "f(k = x)", Ok(vec![0..1, 6..7])),
        ("equal", Python, "f(k==x)", Ok(vec![0..1, 2..3, 5..6])),
        ("top level", Python, "k=x", Ok(vec![0..1, 2..3])),
        ("nested", Python, "a(b(c=d))", Ok(vec![0..1, 2..3, 6..7])),
        ("nonformat", Python, "r'f{x}'", Ok(vec![])),
        ("triple", Python, "'''x\n#y'''", Ok(vec![])),
        ("integer division", Python, "a//b", Ok(vec![0..1, 3..4])),
        ("line comment", Rust, "x // y", Err("a comment")),
        ("block comment", Rust, "/* x */", Err("a comment")),
        ("hash comment", Python, "x # y", Err("a comment")),
        ("open raw", Rust, "r#\"x\"", Err("an unclosed string")),
        ("open single", Python, "'x", Err("an unclosed string")),
        ("captured", Rust, "\"{name}\"", Err("a format string")),
        ("raw capture", Rust, "r#\"{_x}\"#", Err("a format string")),
        ("formatted", Python, "f'plain'", Err("a format string")),
        ("mixed formatted", Python, "rF'''{xx}'''", Err("a format string")),
        ("go field", Go, "c.x + x", Ok(vec![0..1, 6..7])),
        ("go raw", Go, "`c.x`", Ok(vec![])),
        ("swift label", Swift, "f(v: v)", Ok(vec![0..1, 5..6])),
        ("optional field", TypeScript, "x?.x", Ok(vec![0..1; 1])),
        ("dollar name", TypeScript, "$x.x + x$", Ok(vec![0..2, 7..9])),
        ("property", TypeScript, "f({v: v})", Ok(vec![0..1, 6..7])),
        ("conditional", TypeScript, "x ? y : z", Ok(vec![0..1, 4..5, 8..9])),
    ] {
        assert_eq!(free_identifiers(text, language), expected.map_err(String::from), "{label}");
    }
}
