// codechi:test zut
use crate::language::Language::{Rust, Python, Swift, TypeScript, Go};
use super::line_code;

#[test]
fn line_code_rows() {
    for (case, line, lang, want) in [
        ("swift comments", " a /* b */ c // d", Some(Swift), Some("a  c")),
        ("python tail", "  café() # note", Some(Python), Some("café()")),
        ("quoted hash", " @a('#') # note", Some(Python), Some("@a('#')")),
        ("triple quote", "\"\"\"open", Some(Python), None),
        ("rust tail", " #[a] // note", Some(Rust), Some("#[a]")),
        ("rust open tail", "b\"] // note", Some(Rust), Some("b\"] // note")),
        ("go tail", ") // end", Some(Go), Some(")")),
        ("other raw", "  x // note ", None, Some("x // note")),
        ("typescript trailing line comment", "f() // c", Some(TypeScript), Some("f()")),
        ("typescript closed block comment", "a /* c */ b", Some(TypeScript), Some("a  b")),
        ("typescript quoted comment", "'//' // c", Some(TypeScript), Some("'//'")),
    ] {
        assert_eq!(line_code(line, lang).as_deref(), want, "{case}");
    }
}
