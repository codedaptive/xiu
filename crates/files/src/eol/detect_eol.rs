//! detect_eol: a text's line ending, taken from its first line break; LF when it has none.

use super::Eol;

pub fn detect_eol(text: &str) -> Eol {
    match text.find('\n') {
        Some(at) if text[..at].ends_with('\r') => Eol::Crlf,
        _ => Eol::Lf,
    }
}
