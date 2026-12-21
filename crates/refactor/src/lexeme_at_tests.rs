// codechi:test zut
use crate::language::Language::{Python, Rust};
use crate::lexeme_at::lexeme_at;

#[test]
fn lexeme_at_rows() {
    for (text, language) in [("#", Rust), ("/*", Python)] {
        assert_eq!(lexeme_at(text.as_bytes(), 0, language), Ok(None), "{text:?}");
    }
}
