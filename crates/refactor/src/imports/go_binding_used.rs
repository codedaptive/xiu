use super::ImportRefusal;
use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::place_span;
use crate::unclosed::Unclosed;
use ting::ReferencePlace;

const UNSERVED: &str = "a bare, stale or mismatched use of the moved name";

enum Prefix {
    Other,
    Dot,
    Binding,
    Qualified,
}

pub(super) fn go_binding_used(
    file_lines: &[&str], binding: &str, item: &str, uses: &[&ReferencePlace],
) -> Result<bool, ImportRefusal> {
    let text = file_lines.join("\n");
    let (used, served) = scan(&text, binding, item);
    let is_served = |place: &&ReferencePlace| {
        place_span(text.as_bytes(), place.line, place.col, place.end_col).is_some_and(|span| served.contains(&span))
    };
    if !uses.iter().all(is_served) {
        return Err(ImportRefusal::UnsafeMove { form: UNSERVED });
    }
    Ok(used)
}

fn scan(text: &str, binding: &str, item: &str) -> (bool, Vec<(usize, usize)>) {
    let mut rest = text;
    let mut prefix = Prefix::Other;
    let mut used = false;
    let mut served = Vec::new();
    loop {
        let (token, tail) = match next_token(rest) {
            Ok(Some(pair)) => pair,
            Ok(None) => return (used, served),
            Err(_) => return (true, served),
        };
        rest = tail;
        prefix = match (prefix, token) {
            (Prefix::Binding, ".") => Prefix::Qualified,
            (_, ".") => Prefix::Dot,
            (Prefix::Qualified, name) if name == item => {
                let end = text.len() - tail.len();
                served.push((end - name.len(), end));
                Prefix::Other
            }
            (Prefix::Qualified, name) if name.starts_with(|c: char| c == '_' || c.is_alphabetic()) => {
                used = true;
                Prefix::Other
            }
            (Prefix::Other | Prefix::Binding, name) if name == binding => Prefix::Binding,
            _ => Prefix::Other,
        };
    }
}

fn next_token(mut text: &str) -> Result<Option<(&str, &str)>, Unclosed> {
    loop {
        text = text.trim_ascii_start();
        let len = match lexeme_at(text.as_bytes(), 0, Language::Go)? {
            Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end)) => {
                text = &text[end..];
                continue;
            }
            Some(Lexeme::Literal(end)) => end,
            None if text.starts_with("...") => 3,
            None => text.bytes().take_while(|&b| identifier_byte(b)).count().max(1),
        };
        return Ok(text.split_at_checked(len));
    }
}
