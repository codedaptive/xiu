use crate::imports::rust_line_code;
use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn line_code(line: &str, language: Option<Language>) -> Option<String> {
    match language {
        Some(Language::Rust) => return rust_line_code(line),
        None => return Some(line.trim().to_owned()),
        Some(Language::Python) => {}
    }
    let bytes = line.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match skip_literal(bytes, at, Language::Python).ok()? {
            Some(end) => at = end,
            None if bytes[at] == b'#' => break,
            None => at += 1,
        }
    }
    Some(line[..at].trim().to_owned())
}
