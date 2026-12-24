use std::ops::Range;

use super::trailing_word_len::trailing_word_len;
use super::word_len::word_len;
use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

pub(super) fn free_identifiers(text: &str, language: Language) -> Result<Vec<Range<usize>>, String> {
    let bytes = text.as_bytes();
    let mut names = Vec::new();
    let mut groups = Vec::new();
    let mut headers = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        match lexeme_at(bytes, at, language) {
            Ok(Some(Lexeme::Literal(end))) if formatted(&bytes[at..end], language) => {
                return Err("a format string".into());
            }
            Ok(Some(Lexeme::Literal(end))) => {
                at = end;
                continue;
            }
            Err(Unclosed::Literal) => return Err("an unclosed string".into()),
            Ok(Some(_)) | Err(Unclosed::BlockComment(_)) => return Err("a comment".into()),
            Ok(None) => {}
        }
        if identifier_byte(bytes[at]) {
            let end = token_end(bytes, at);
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

fn bracket(bytes: &[u8], language: Language, groups: &mut Vec<bool>, headers: &mut Vec<usize>) {
    let in_header = headers.last() == Some(&groups.len());
    let byte = bytes[bytes.len() - 1];
    if in_header && matches!(byte, b'{' | b'}' | b';' | b',' | b')' | b']') {
        headers.pop();
    }
    match byte {
        b'{' => groups.push(language == Language::Rust && !in_header && struct_name(&bytes[..bytes.len() - 1])),
        b'(' | b'[' => groups.push(false),
        b')' | b']' | b'}' => {
            groups.pop();
        }
        _ => {}
    }
}

fn token_end(bytes: &[u8], at: usize) -> usize {
    let mut end = at + word_len(&bytes[at..]);
    if bytes[at].is_ascii_digit() && matches!(bytes[end..], [b'.', b'0'..=b'9', ..]) {
        end += 1;
        end += word_len(&bytes[end..]);
    }
    end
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

fn free(text: &str, at: usize, end: usize, language: Language, groups: &[bool]) -> Result<bool, String> {
    let before = &text[..at];
    if text.as_bytes()[at].is_ascii_digit() || (language == Language::Rust && before.ends_with('\'')) {
        return Ok(false);
    }
    let left = before.trim_end();
    if (left.ends_with('.') && !left.ends_with("..")) || left.ends_with("::") {
        return Ok(false);
    }
    let right = text[end..].trim_start();
    match language {
        Language::Python => Ok(groups.is_empty() || !right.starts_with('=') || right.starts_with("==")),
        Language::Rust | Language::Swift | Language::TypeScript | Language::Go => rust_name(left, right, groups.last() == Some(&true)),
    }
}

fn rust_name(left: &str, right: &str, in_struct: bool) -> Result<bool, String> {
    if in_struct && left.ends_with(['{', ',']) && right.starts_with([',', '}']) {
        return Err("a struct field shorthand".into());
    }
    Ok(!right.starts_with(':') || right.starts_with("::"))
}

fn formatted(literal: &[u8], language: Language) -> bool {
    match language {
        Language::Python => literal.iter().take_while(|b| !matches!(b, b'\'' | b'"'))
            .any(|b| matches!(b, b'f' | b'F')),
        Language::Rust | Language::Swift | Language::TypeScript | Language::Go => literal.windows(2).any(|w| {
            w[0] == b'{' && identifier_byte(w[1]) && !w[1].is_ascii_digit()
        }) && !literal.starts_with(b"'") && !literal.starts_with(b"b'"),
    }
}
