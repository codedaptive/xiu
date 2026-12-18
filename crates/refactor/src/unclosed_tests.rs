// codechi:test zut
use crate::language::Language::{Python, Rust};
use crate::unclosed::Unclosed::{BlockComment, Literal};
use crate::lexeme_at::lexeme_at;

#[test]
fn lexeme_at_unclosed_rows() {
    let rows = [
        ("/* a /* b", Rust, BlockComment(2)),
        ("\"x", Rust, Literal),
        ("'x", Python, Literal),
    ];
    for (text, language, expected) in rows {
        assert_eq!(lexeme_at(text.as_bytes(), 0, language), Err(expected), "{text:?}");
    }
}
