use std::ops::Range;

use super::{await_interpolation::await_interpolation, identifier_len::identifier_len};
use super::{inline_language::InlineLanguage, trailing_word_len::trailing_word_len, word_len::word_len};
use crate::identifier_byte::identifier_byte;
use crate::{lexeme::Lexeme, lexeme_at::lexeme_at, unclosed::Unclosed};

pub(super) fn free_identifiers(text: &str, language: InlineLanguage) -> Result<Vec<Range<usize>>, String> {
    let bytes = text.as_bytes();
    let (mut names, mut groups, mut headers) = (Vec::new(), Vec::new(), Vec::new());
    let mut at = 0;
    while at < bytes.len() {
        if let Some(end) = literal_end(text, at, language)? {
            at = end;
            continue;
        }
        if let Some(end) = token_end(bytes, at, language) {
            if &bytes[at..end] == b"if" && !bytes[..at].ends_with(b"r#") {
                headers.push(groups.len());
            }
            if free(text, at, end, language, &groups)? {
                names.push(at..end);
            }
            at = end;
            continue;
        }
        bracket(&bytes[..=at], language, &mut groups, &mut headers);
        at += 1;
    }
    Ok(names)
}

fn bracket(bytes: &[u8], language: InlineLanguage, groups: &mut Vec<bool>, headers: &mut Vec<usize>) {
    let in_header = headers.last() == Some(&groups.len());
    let byte = bytes[bytes.len() - 1];
    if in_header && matches!(byte, b'{' | b'}' | b';' | b',' | b')' | b']') {
        headers.pop();
    }
    match byte {
        b'{' => groups.push(match language {
            InlineLanguage::Rust => !in_header && struct_name(&bytes[..bytes.len() - 1]),
            InlineLanguage::Go | InlineLanguage::TypeScript => true,
            _ => false,
        }),
        b'(' => groups.push(language == InlineLanguage::Swift),
        b'[' => groups.push(false),
        b')' | b']' | b'}' => {
            groups.pop();
        }
        _ => {}
    }
}

fn token_end(bytes: &[u8], at: usize, language: InlineLanguage) -> Option<usize> {
    let mut end = at + identifier_len(&bytes[at..], language);
    if bytes[at].is_ascii_digit() && matches!(bytes[end..], [b'.', b'0'..=b'9', ..]) {
        end += 1;
        end += word_len(&bytes[end..]);
    }
    (end > at).then_some(end)
}

fn struct_name(prefix: &[u8]) -> bool {
    let mut name = prefix.trim_ascii_end();
    if name.ends_with(b">") {
        let mut depth = 0;
        for (at, byte) in name.iter().enumerate().rev() {
            match byte {
                b'>' => depth += 1,
                b'<' if depth == 1 => {
                    name = name[..at].trim_ascii_end();
                    if name.ends_with(b"::") {
                        return true;
                    }
                    break;
                }
                b'<' => depth -= 1,
                _ => {}
            }
        }
    }
    name[name.len() - trailing_word_len(name)..].first().is_some_and(u8::is_ascii_uppercase)
}

fn free(text: &str, at: usize, end: usize, language: InlineLanguage, groups: &[bool]) -> Result<bool, String> {
    let before = &text[..at];
    if text.as_bytes()[at].is_ascii_digit() || (language == InlineLanguage::Rust && before.ends_with('\'')) {
        return Ok(false);
    }
    let left = before.trim_end();
    if (left.ends_with('.') && !left.ends_with("..")) || left.ends_with("::") {
        return Ok(false);
    }
    let right = text[end..].trim_start();
    let keyed = groups.last() == Some(&true);
    match language {
        InlineLanguage::Python => Ok(groups.is_empty() || !right.starts_with('=') || right.starts_with("==")),
        InlineLanguage::Rust => rust_name(left, right, keyed),
        InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript => {
            c3_name(left, right, keyed, language)
        }
    }
}

fn c3_name(left: &str, right: &str, keyed: bool, language: InlineLanguage) -> Result<bool, String> {
    let key = keyed && left.ends_with(['(', '{', ',']);
    if language == InlineLanguage::TypeScript && key && right.starts_with([',', '}']) {
        return Err("an object property shorthand".into());
    }
    Ok(!(left.ends_with(".#") || key && right.starts_with(':')))
}

fn rust_name(left: &str, right: &str, in_struct: bool) -> Result<bool, String> {
    if in_struct && left.ends_with(['{', ',']) && right.starts_with([',', '}']) {
        return Err("a struct field shorthand".into());
    }
    Ok(!right.starts_with(':') || right.starts_with("::"))
}

fn literal_end(text: &str, at: usize, language: InlineLanguage) -> Result<Option<usize>, &'static str> {
    let bytes = text.as_bytes();
    let tail = &text[at..];
    let (end, has_fields) = if (language == InlineLanguage::Swift && tail.trim_start_matches('#').starts_with('"'))
        || (language == InlineLanguage::TypeScript && tail.starts_with('`'))
    {
        let (len, parts) = await_interpolation(tail, language).ok_or("an unclosed string")?;
        (at + len, !parts.is_empty())
    } else {
        match lexeme_at(bytes, at, language.into()) {
            Ok(Some(Lexeme::Literal(end))) => (end, formatted(&bytes[at..end], language)),
            Err(Unclosed::Literal) => return Err("an unclosed string"),
            Ok(Some(_)) | Err(Unclosed::BlockComment(_)) => return Err("a comment"),
            Ok(None) => return Ok(None),
        }
    };
    if has_fields { Err("a format string") } else { Ok(Some(end)) }
}

fn formatted(literal: &[u8], language: InlineLanguage) -> bool {
    match language {
        InlineLanguage::Go | InlineLanguage::Swift | InlineLanguage::TypeScript => false,
        InlineLanguage::Python => literal.iter().take_while(|b| !matches!(b, b'\'' | b'"'))
            .any(|b| matches!(b, b'f' | b'F')),
        InlineLanguage::Rust => literal.windows(2).any(|w| {
            w[0] == b'{' && identifier_byte(w[1]) && !w[1].is_ascii_digit()
        }) && !literal.starts_with(b"'") && !literal.starts_with(b"b'"),
    }
}
