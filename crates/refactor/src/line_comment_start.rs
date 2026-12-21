use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;

pub(crate) fn line_comment_start(line: &str, language: Language) -> Result<usize, ()> {
    let mut at = 0;
    while at < line.len() {
        match lexeme_at(line.as_bytes(), at, language).map_err(|_| ())? {
            Some(Lexeme::LineComment(_)) => break,
            Some(Lexeme::Literal(end) | Lexeme::BlockComment(end)) => at = end,
            None => at += 1,
        }
    }
    Ok(at)
}
