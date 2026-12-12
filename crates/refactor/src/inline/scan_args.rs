use std::ops::Range;

use super::language::Language;
use super::skip_literal::skip_literal;

pub(super) fn scan_args(
    content: &[u8],
    open: usize,
    name: &str,
    language: Language,
) -> Result<(usize, Vec<Range<usize>>), String> {
    let mut args = Vec::new();
    let mut closes = vec![b')'];
    let mut start = open + 1;
    let mut at = start;
    while at < content.len() {
        if let Some(end) = skip_literal(content, at, language).map_err(|_| "an unclosed string")? {
            at = end;
            continue;
        }
        if identifier_byte(content[at]) {
            at = check_word(content, at, name, language)?;
            continue;
        }
        punctuation(&content[at..], language, &mut closes)?;
        if closes.is_empty() {
            if let Some(arg) = trimmed(content, start, at) {
                args.push(arg);
            }
            return Ok((at + 1, args));
        }
        if content[at] == b',' && closes.len() == 1 {
            args.push(trimmed(content, start, at).ok_or("an empty argument")?);
            start = at + 1;
        }
        at += 1;
    }
    Err("unbalanced brackets".into())
}

fn punctuation(bytes: &[u8], language: Language, closes: &mut Vec<u8>) -> Result<(), String> {
    match (language, bytes) {
        (Language::Python, [b'#', ..]) | (Language::Rust, [b'/', b'/' | b'*', ..]) => {
            return Err("a comment".into());
        }
        (_, [b'(', ..]) => closes.push(b')'),
        (_, [b'[', ..]) => closes.push(b']'),
        (_, [b'{', ..]) => closes.push(b'}'),
        (_, [close @ (b')' | b']' | b'}'), ..]) if closes.pop() != Some(*close) => {
            return Err("unbalanced brackets".into());
        }
        _ => {}
    }
    Ok(())
}

fn identifier_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b >= 128
}

fn check_word(content: &[u8], start: usize, name: &str, language: Language) -> Result<usize, String> {
    let end = start + content[start..].iter().take_while(|b| identifier_byte(**b)).count();
    let after = content[end..].trim_ascii_start();
    if after.starts_with(b"(") && &content[start..end] == name.as_bytes() {
        return Err(format!("another call of `{name}`"));
    }
    if language == Language::Rust && !content[start].is_ascii_digit()
        && after.starts_with(b"!") && !after.starts_with(b"!=")
    {
        return Err("a macro".into());
    }
    Ok(end)
}

fn trimmed(content: &[u8], start: usize, end: usize) -> Option<Range<usize>> {
    let tail = content[start..end].trim_ascii_start();
    let first = end - tail.len();
    (!tail.is_empty()).then(|| first..first + tail.trim_ascii_end().len())
}
