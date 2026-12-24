// codechi:test zut
use crate::language::Language::{Rust, Python, Swift, TypeScript, Go};
use crate::skip_literal::skip_literal;

#[test]
fn skip_literal_rows() {
    for (label, language, text, at, expected) in [
        ("go raw backslash", Go, r"`x\`!", 0, Ok(Some(4))),
        ("swift escaped quote", Swift, r#""a\"b"!"#, 0, Ok(Some(6))),
        ("swift triple", Swift, "\"\"\"a\n\"b\"\n\"\"\"!", 0, Ok(Some(12))),
        ("swift newline", Swift, "\"a\nb\"", 0, Err(())),
        ("swift single quote", Swift, "'x'", 0, Ok(None)),
        ("swift missing end", Swift, "\"open", 0, Err(())),
        ("ordinary name", Rust, "root", 0, Ok(None)),
        ("absolute offset", Rust, "x + \"hi\"!", 4, Ok(Some(8))),
        ("escaped quote", Rust, r#""a\"b"!"#, 0, Ok(Some(6))),
        ("multiline", Rust, "\"a\nb\"", 0, Ok(Some(5))),
        ("byte string", Rust, "b\"a\"", 0, Ok(Some(4))),
        ("raw slash", Rust, "r\"a\\\"!", 0, Ok(Some(5))),
        ("raw hashes", Rust, "r##\"a\"#b\"##!", 0, Ok(Some(11))),
        ("raw bytes", Rust, "br\"x\"", 0, Ok(Some(5))),
        ("hashed bytes", Rust, "br#\"x\"#", 0, Ok(Some(7))),
        ("raw identifier", Rust, "r#type", 0, Ok(None)),
        ("joined prefix", Rust, "ar\"x\"", 1, Ok(None)),
        ("unicode before prefix", Rust, "ébr\"x\"", 2, Ok(None)),
        ("short raw close", Rust, "r##\"x\"#", 0, Err(())),
        ("dangling escape", Rust, "\"x\\", 0, Err(())),
        ("char", Rust, "'x' + y", 0, Ok(Some(3))),
        ("multibyte char", Rust, "'水'", 0, Ok(Some(5))),
        ("byte char", Rust, "b'x'", 0, Ok(Some(4))),
        ("line feed", Rust, r"'\n'", 0, Ok(Some(4))),
        ("escaped tick", Rust, r"'\''", 0, Ok(Some(4))),
        ("hex escape", Rust, r"'\x2c'", 0, Ok(Some(6))),
        ("unicode escape", Rust, r"'\u{1F600}'", 0, Ok(Some(11))),
        ("lifetime", Rust, "'a + 'b", 0, Ok(None)),
        ("static lifetime", Rust, "'static", 0, Ok(None)),
        ("single", Python, "'abc',", 0, Ok(Some(5))),
        ("double", Python, "\"abc\"", 0, Ok(Some(5))),
        ("triple single", Python, "'''a'\nb'''!", 0, Ok(Some(10))),
        ("triple double", Python, "\"\"\"x\n\"\"\"", 0, Ok(Some(8))),
        ("mixed prefix", Python, "Fr'{x}'", 0, Ok(Some(7))),
        ("raw escape", Python, r"Rb'a\'b'", 0, Ok(Some(8))),
        ("unicode prefix", Python, "U'hi'", 0, Ok(Some(5))),
        ("too many letters", Python, "bfr'x'", 0, Ok(None)),
        ("digit before prefix", Python, "2f'x'", 1, Ok(None)),
        ("underscore before prefix", Python, "_r'x'", 1, Ok(None)),
        ("escaped newline", Python, "'a\\\nb'", 0, Ok(Some(6))),
        ("newline", Python, "'a\nb'", 0, Err(())),
        ("missing end", Python, "b'abc", 0, Err(())),
        ("short triple close", Python, "'''x''", 0, Err(())),
        ("typescript single", TypeScript, "'abc'!", 0, Ok(Some(5))),
        ("typescript double", TypeScript, "\"abc\"!", 0, Ok(Some(5))),
        ("typescript template", TypeScript, "`a\nb`!", 0, Ok(Some(5))),
        ("typescript unclosed quote", TypeScript, "'abc", 0, Err(())),
    ] {
        assert_eq!(skip_literal(text.as_bytes(), at, language), expected, "{label}");
    }
}
