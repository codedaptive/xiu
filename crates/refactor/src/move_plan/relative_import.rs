use crate::imports::python_from_rest;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use ting::ImportLine;

pub(crate) fn relative_import(import: &ImportLine) -> bool {
    let text = import.text.trim_start();
    if let Some(rest) = python_from_rest(text) {
        return rest.trim_start().starts_with('.');
    }
    if text.strip_prefix("import").is_some_and(|rest| rest.starts_with(char::is_whitespace)) {
        return false;
    }
    rust_code(text).split(';').any(|statement| {
        statement.match_indices("use").any(|(at, keyword)| {
            let rest = &statement[at + keyword.len()..];
            (at == 0 || statement[..at].ends_with(|c: char| c.is_whitespace() || c == ')'))
                && rest.starts_with(|c: char| c.is_whitespace() || c == '{')
                && rest.split(['{', ',']).map(str::trim_start).any(|path| {
                    path.starts_with("super::") || path.starts_with("self::") || path.starts_with("::")
                })
        })
    })
}

fn rust_code(text: &str) -> String {
    let mut code = String::new();
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        match lexeme_at(text.as_bytes(), at, Language::Rust) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end) | Lexeme::Literal(end))) => {
                code.push(' ');
                at = end;
            }
            Ok(None) => {
                code.push(c);
                at += c.len_utf8();
            }
            Err(_) => break,
        }
    }
    code
}
