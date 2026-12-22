use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;

pub(crate) fn python_statements(line: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut at = 0;
    while at < line.len() {
        match lexeme_at(line.as_bytes(), at, Language::Python) {
            Ok(Some(Lexeme::LineComment(_))) => break,
            Ok(Some(Lexeme::Literal(end) | Lexeme::BlockComment(end))) => at = end,
            Ok(None) if line.as_bytes()[at] == b';' => {
                parts.push(&line[start..at]);
                at += 1;
                start = at;
            }
            Ok(None) => at += 1,
            Err(_) => at = line.len(),
        }
    }
    parts.push(&line[start..at]);
    parts
}
