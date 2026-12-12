use std::ops::Range;

use super::language::Language;
use super::skip_literal::skip_literal;

pub(super) fn free_identifiers(text: &str, language: Language) -> Result<Vec<Range<usize>>, String> {
    let bytes = text.as_bytes();
    let mut names = Vec::new();
    let mut depth = 0usize;
    let mut at = 0;
    while at < bytes.len() {
        if let Some(end) = skip_literal(bytes, at, language).map_err(|_| "an unclosed string")? {
            if formatted(&bytes[at..end], language) {
                return Err("a format string".into());
            }
            at = end;
            continue;
        }
        if identifier_byte(bytes[at]) {
            let end = token_end(bytes, at);
            if free(text, at, end, language, depth) {
                names.push(at..end);
            }
            at = end;
            continue;
        }
        match (language, &bytes[at..]) {
            (Language::Rust, [b'/', b'/' | b'*', ..]) | (Language::Python, [b'#', ..]) => {
                return Err("a comment".into());
            }
            (_, [b'(' | b'[' | b'{', ..]) => depth += 1,
            (_, [b')' | b']' | b'}', ..]) => depth = depth.saturating_sub(1),
            _ => {}
        }
        at += 1;
    }
    Ok(names)
}

fn identifier_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 128
}

fn token_end(bytes: &[u8], at: usize) -> usize {
    let mut end = at + bytes[at..].iter().take_while(|b| identifier_byte(**b)).count();
    if bytes[at].is_ascii_digit() && matches!(bytes[end..], [b'.', b'0'..=b'9', ..]) {
        end += 1;
        end += bytes[end..].iter().take_while(|b| identifier_byte(**b)).count();
    }
    end
}

fn free(text: &str, at: usize, end: usize, language: Language, depth: usize) -> bool {
    let before = &text[..at];
    if text.as_bytes()[at].is_ascii_digit() || (language == Language::Rust && before.ends_with('\'')) {
        return false;
    }
    let left = before.trim_end();
    if left.ends_with('.') || left.ends_with("::") {
        return false;
    }
    let right = text[end..].trim_start();
    !(language == Language::Python && depth > 0 && right.starts_with('=') && !right.starts_with("=="))
}

fn formatted(literal: &[u8], language: Language) -> bool {
    match language {
        Language::Python => literal.iter().take_while(|b| !matches!(b, b'\'' | b'"'))
            .any(|b| matches!(b, b'f' | b'F')),
        Language::Rust => literal.windows(2).any(|w| {
            w[0] == b'{' && identifier_byte(w[1]) && !w[1].is_ascii_digit()
        }) && !literal.starts_with(b"'") && !literal.starts_with(b"b'"),
    }
}
