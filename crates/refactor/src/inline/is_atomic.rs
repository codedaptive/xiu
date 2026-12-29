use crate::name_byte::name_byte;
use super::inline_language::InlineLanguage;
use crate::skip_literal::skip_literal;

pub(super) fn is_atomic(text: &str, language: InlineLanguage) -> bool {
    let bytes = text.trim().as_bytes();
    let Some(mut at) = primary(bytes, language) else {
        return false;
    };
    while at < bytes.len() {
        let next = match bytes[at] {
            b'(' | b'[' => group(bytes, at, language),
            b'.' if bytes.get(at + 1).is_some_and(u8::is_ascii_digit) => {
                Some(at + 1 + bytes[at + 1..].iter().take_while(|b| b.is_ascii_digit()).count())
            }
            b'.' => identifier(bytes, at + 1, language),
            _ => None,
        };
        let Some(end) = next else { return false };
        at = end;
    }
    true
}

fn primary(bytes: &[u8], language: InlineLanguage) -> Option<usize> {
    if let Some(end) = skip_literal(bytes, 0, language.into()).ok()? {
        return Some(end);
    }
    match bytes {
        [b'(' | b'[', ..] => group(bytes, 0, language),
        [b'0'..=b'9', ..] => Some(number(bytes, 0)),
        [b'.', b'0'..=b'9', ..]
            if matches!(language, InlineLanguage::Python | InlineLanguage::Go | InlineLanguage::TypeScript) => {
            Some(number(bytes, 1))
        }
        _ => {
            let mut end = identifier(bytes, 0, language)?;
            while language == InlineLanguage::Rust && bytes[end..].starts_with(b"::") {
                end = identifier(bytes, end + 2, language)?;
            }
            Some(end)
        }
    }
}

fn identifier(bytes: &[u8], at: usize, language: InlineLanguage) -> Option<usize> {
    if bytes.get(at)?.is_ascii_digit() {
        return None;
    }
    let dollar = language == InlineLanguage::TypeScript;
    let len = bytes[at..].iter().take_while(|&&b| name_byte(b, dollar)).count();
    (len > 0).then_some(at + len)
}

fn number(bytes: &[u8], start: usize) -> usize {
    let mut end = start;
    while matches!(bytes.get(end), Some(b'0'..=b'9' | b'_')) {
        end += 1;
    }
    if start == 0 && matches!(bytes[end..], [b'.', b'0'..=b'9', ..] | [b'.']) {
        return number(bytes, end + 1);
    }
    if matches!(bytes[end..], [b'e' | b'E', b'+' | b'-', b'0'..=b'9', ..]) {
        end += 2;
    }
    end + bytes[end..].iter().take_while(|b| b.is_ascii_alphanumeric() || **b == b'_').count()
}

fn group(bytes: &[u8], mut at: usize, language: InlineLanguage) -> Option<usize> {
    let mut closes = Vec::new();
    while at < bytes.len() {
        if let Some(end) = skip_literal(bytes, at, language.into()).ok()? {
            at = end;
            continue;
        }
        match bytes[at] {
            b'(' => closes.push(b')'),
            b'[' => closes.push(b']'),
            b'{' => closes.push(b'}'),
            close @ (b')' | b']' | b'}') if closes.pop() != Some(close) => return None,
            _ => {}
        }
        at += 1;
        if closes.is_empty() {
            return Some(at);
        }
    }
    None
}
