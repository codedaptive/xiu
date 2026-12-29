use std::ops::Range;

use crate::name_byte::name_byte;
use super::inline_language::InlineLanguage;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

pub(super) fn scan_args(
    content: &[u8],
    open: usize,
    name: &str,
    language: InlineLanguage,
) -> Result<(usize, Vec<Range<usize>>), String> {
    let mut args = Vec::new();
    let mut closes = vec![b')'];
    let mut start = open + 1;
    let mut at = start;
    while at < content.len() {
        match lexeme_at(content, at, language.into()) {
            Ok(Some(Lexeme::Literal(end))) => {
                at = end;
                continue;
            }
            Err(Unclosed::Literal) => return Err("an unclosed string".into()),
            Ok(Some(_)) | Err(Unclosed::BlockComment(_)) => return Err("a comment".into()),
            Ok(None) => {}
        }
        if name_byte(content[at], language == InlineLanguage::TypeScript) {
            at = check_word(content, at, name, language)?;
            continue;
        }
        punctuation(content[at], &mut closes)?;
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

fn punctuation(byte: u8, closes: &mut Vec<u8>) -> Result<(), String> {
    match byte {
        b'(' => closes.push(b')'),
        b'[' => closes.push(b']'),
        b'{' => closes.push(b'}'),
        b')' | b']' | b'}' if closes.pop() != Some(byte) => {
            return Err("unbalanced brackets".into());
        }
        _ => {}
    }
    Ok(())
}

fn check_word(content: &[u8], start: usize, name: &str, language: InlineLanguage) -> Result<usize, String> {
    let dollar = language == InlineLanguage::TypeScript;
    let end = start + content[start..].iter().take_while(|b| name_byte(**b, dollar)).count();
    let after = content[end..].trim_ascii_start();
    if after.starts_with(b"(") && &content[start..end] == name.as_bytes() {
        return Err(format!("another call of `{name}`"));
    }
    if language == InlineLanguage::Rust && !content[start].is_ascii_digit()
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
