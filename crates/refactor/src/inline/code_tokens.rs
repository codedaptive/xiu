use super::await_interpolation::await_interpolation;
use super::inline_language::InlineLanguage;
use super::raw_token::raw_token;
use super::scan_token::scan_token;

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
