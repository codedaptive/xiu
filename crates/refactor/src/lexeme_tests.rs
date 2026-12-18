// codechi:test zut
use crate::language::Language::{Python, Rust};
use crate::lexeme::Lexeme::{BlockComment, LineComment, Literal};
use crate::lexeme_at::lexeme_at;

#[test]
fn lexeme_at_lexeme_rows() {
    let rows = [
        ("x // c\r\ny", 2, Rust, LineComment(6)),
        ("// c", 0, Rust, LineComment(4)),
        ("x # c\ny", 2, Python, LineComment(5)),
        ("# c", 0, Python, LineComment(3)),
        ("/* a /* b */ c */", 0, Rust, BlockComment(17)),
        ("x /**/ y", 2, Rust, BlockComment(6)),
        ("\"//\"", 0, Rust, Literal(4)),
        ("'#'", 0, Python, Literal(3)),
    ];
    for (text, at, language, expected) in rows {
        assert_eq!(lexeme_at(text.as_bytes(), at, language), Ok(Some(expected)), "{text:?}");
    }
}
