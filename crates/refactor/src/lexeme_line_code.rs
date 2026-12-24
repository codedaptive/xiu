use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

pub(crate) fn lexeme_line_code(line: &str, language: Language) -> Option<String> {
    let mut code = String::new();
    let mut at = 0;
    while let Some(c) = line[at..].chars().next() {
        let end = match lexeme_at(line.as_bytes(), at, language) {
            Ok(Some(Lexeme::LineComment(_))) => break,
            Ok(Some(Lexeme::BlockComment(end))) => {
                at = end;
                continue;
            }
            Ok(Some(Lexeme::Literal(end))) => end,
            Ok(None) if line[at..].starts_with("*/") => return None,
            Ok(None) => at + c.len_utf8(),
            Err(Unclosed::Literal) => line.len(),
            Err(Unclosed::BlockComment(_)) => return None,
        };
        code.push_str(&line[at..end]);
        at = end;
    }
    Some(code.trim().to_owned())
}
