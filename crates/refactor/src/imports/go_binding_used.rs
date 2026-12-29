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
    Binding(usize),
    Qualified(usize),
}

pub(super) fn go_binding_used<'a>(
    file_lines: &[&str], bindings: &[&'a str], item: &str, uses: &[&ReferencePlace],
) -> Result<Option<&'a str>, ImportRefusal> {
    let text = file_lines.join("\n");
    let (used, served) = scan(&text, bindings, item);
    let is_served = |place: &&ReferencePlace| {
        place_span(text.as_bytes(), place.line, place.col, place.end_col).is_some_and(|span| served.contains(&span))
    };
    if !uses.iter().all(is_served) {
        return Err(ImportRefusal::UnsafeMove { form: UNSERVED });
    }
    Ok(used)
}

fn scan<'a>(text: &str, bindings: &[&'a str], item: &str) -> (Option<&'a str>, Vec<(usize, usize)>) {
    let mut rest = text;
    let mut prefix = Prefix::Other;
    let mut used = bindings.len();
    let mut served = Vec::new();
    loop {
        let (token, tail) = match next_token(rest) {
            Ok(Some(pair)) => pair,
            Ok(None) => return (bindings.get(used).copied(), served),
            Err(_) => return (bindings.first().copied(), served),
        };
        rest = tail;
        prefix = match (prefix, token) {
            (Prefix::Binding(at), ".") => Prefix::Qualified(at),
            (_, ".") => Prefix::Dot,
            (Prefix::Qualified(_), name) if name == item => {
                let end = text.len() - tail.len();
                served.push((end - name.len(), end));
                Prefix::Other
            }
            (Prefix::Qualified(at), name) if name.starts_with(|c: char| c == '_' || c.is_alphabetic()) => {
                used = used.min(at);
                Prefix::Other
            }
            (Prefix::Other | Prefix::Binding(_), name) => {
                bindings.iter().position(|&binding| binding == name).map_or(Prefix::Other, Prefix::Binding)
            }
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
