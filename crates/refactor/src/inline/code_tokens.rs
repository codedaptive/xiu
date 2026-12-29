use super::await_interpolation::await_interpolation;
use super::inline_language::InlineLanguage;
use super::scan_token::scan_token;
use super::word_char::word_char;

const BEFORE_REGEX: &[&str] = &[
    "(", "[", "{", ",", ";", ":", "=", "?", "&", "|", "^", "~", "+", "-", "*", "%", "/",
    "return", "typeof", "void", "delete", "throw", "case", "in", "instanceof",
];

pub(super) fn code_tokens<'a>(
    body: &'a str, language: InlineLanguage, pending: &mut Vec<&'a str>,
) -> Option<Vec<&'a str>> {
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < body.len() {
        if let Some((len, expressions)) = await_interpolation(&body[at..], language) {
            pending.extend(expressions);
            tokens.push(&body[at..at + len]);
            at += len;
            continue;
        }
        let (token, end) = scan_token(body, at, language, |rest| raw_token(rest, &tokens, language)).ok()?;
        if token.is_some() && !body[at..end].trim().is_empty() {
            tokens.push(&body[at..end]);
        }
        at = end;
    }
    Some(tokens)
}

fn raw_token<'a>(rest: &'a str, tokens: &[&str], language: InlineLanguage) -> &'a str {
    if let Some(len) = regex_len(rest, tokens, language) {
        return &rest[..len];
    }
    let tail = rest.trim_start_matches(|c| word_char(c) || matches!(c, '$' | '#'));
    let len = (rest.len() - tail.len()).max(1);
    &rest[..rest.ceil_char_boundary(len)]
}

fn starts_regex(tokens: &[&str]) -> bool {
    match tokens {
        [] | [.., "=", ">"] => true,
        [.., "+", "+"] | [.., "-", "-"] => false,
        [rest @ .., "!"] => starts_regex(rest),
        [.., ".", word] if word.starts_with(char::is_alphabetic) => false,
        [.., last] => BEFORE_REGEX.contains(last),
    }
}

fn regex_len(rest: &str, tokens: &[&str], language: InlineLanguage) -> Option<usize> {
    if !rest.starts_with('/') || !starts_regex(tokens) {
        return None;
    }
    let mut class = false;
    let mut chars = rest.char_indices().skip(1);
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next()?;
            }
            '[' => class = true,
            ']' => class = false,
            '/' if !class => {
                let text = &rest[1..at];
                return (language != InlineLanguage::Swift || text.trim() == text).then_some(at + 1);
            }
            '\n' | '\r' => return None,
            _ => {}
        }
    }
    None
}
