use super::inline_language::InlineLanguage;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::name_byte::name_byte;
use crate::unclosed::Unclosed;
use std::ops::Range;

pub(super) fn receiver_start(
    before: &[u8], language: InlineLanguage,
) -> Result<(&[u8], Option<Range<usize>>), String> {
    let code = through_last_code(before, language);
    if !code.ends_with(b".") || code.ends_with(b"..") {
        return Ok((code, None));
    }
    if matches!(language, InlineLanguage::Rust | InlineLanguage::Python) {
        return Err("is a method call, which is not supported yet".into());
    }
    let left = before.trim_ascii_end().strip_suffix(b".").ok_or("a comment after the receiver")?;
    let end = left.trim_ascii_end().len();
    let start = receiver_name(&left[..end], language).ok_or("an unsupported receiver")?;
    let prefix = through_last_code(&before[..start], language);
    if prefix.ends_with(b".") || before[end..].contains(&b'\n') {
        return Err("an unsupported receiver".into());
    }
    Ok((prefix, Some(start..end)))
}

fn receiver_name(mut left: &[u8], language: InlineLanguage) -> Option<usize> {
    let dollar = language == InlineLanguage::TypeScript;
    loop {
        let len = left.iter().rev().take_while(|b| name_byte(**b, dollar)).count();
        let start = left.len() - len;
        if len == 0 || left[start].is_ascii_digit() || (language != InlineLanguage::Go && &left[start..] == b"super") {
            return None;
        }
        let Some(rest) = left[..start].strip_suffix(b".") else {
            return (!left[..start].ends_with(b"#")).then_some(start);
        };
        left = rest;
    }
}

fn through_last_code(bytes: &[u8], language: InlineLanguage) -> &[u8] {
    let mut at = 0;
    let mut last = 0;
    while at < bytes.len() {
        match lexeme_at(bytes, at, language.into()) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => {
                at = end;
                continue;
            }
            Err(Unclosed::BlockComment(_)) => break,
            Ok(Some(Lexeme::Literal(end))) => at = end,
            Err(Unclosed::Literal) => return &bytes[..=at],
            Ok(None) if bytes[at].is_ascii_whitespace() => {
                at += 1;
                continue;
            }
            Ok(None) => at += 1,
        }
        last = at;
    }
    &bytes[..last]
}
