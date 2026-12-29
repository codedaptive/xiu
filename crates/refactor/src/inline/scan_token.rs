use super::inline_language::InlineLanguage;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

pub(super) fn scan_token<'a>(
    text: &'a str, at: usize, language: InlineLanguage, next: impl FnOnce(&'a str) -> &'a str,
) -> Result<(Option<&'a str>, usize), Unclosed> {
    Ok(match lexeme_at(text.as_bytes(), at, language.into())? {
        Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end)) => (None, end),
        Some(Lexeme::Literal(end)) => (Some("\""), end),
        None => {
            let token = next(&text[at..]);
            (Some(token), at + token.len())
        }
    })
}
