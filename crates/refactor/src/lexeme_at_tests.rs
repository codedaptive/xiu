// codechi:test zut
use crate::language::Language::{Python, Rust};
use crate::lexeme_at::lexeme_at;

#[test]
fn lexeme_at_rows() {
    for (text, language) in [("#", Rust), ("/*", Python)] {
        assert_eq!(lexeme_at(text.as_bytes(), 0, language), Ok(None), "{text:?}");
    }
}

#[test]
fn lexeme_at_lexeme_rows() {
    use crate::lexeme::Lexeme::{BlockComment, LineComment, Literal};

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

#[test]
fn lexeme_at_unclosed_rows() {
    use crate::unclosed::Unclosed::{BlockComment, Literal};

    let rows = [
        ("/* a /* b", Rust, BlockComment(2)),
        ("\"x", Rust, Literal),
        ("'x", Python, Literal),
    ];
    for (text, language, expected) in rows {
        assert_eq!(lexeme_at(text.as_bytes(), 0, language), Err(expected), "{text:?}");
    }
}
