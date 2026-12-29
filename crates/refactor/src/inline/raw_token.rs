use super::inline_language::InlineLanguage;
use super::regex_len::regex_len;
use crate::word_char;

pub(super) fn raw_token<'a>(rest: &'a str, tokens: &[&str], language: InlineLanguage) -> &'a str {
    if let Some(len) = regex_len(rest, tokens, language) {
        return &rest[..len];
    }
    let tail = rest.trim_start_matches(|c| word_char(c) || matches!(c, '$' | '#'));
    let len = (rest.len() - tail.len()).max(1);
    &rest[..rest.ceil_char_boundary(len)]
}
