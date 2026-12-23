use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;

pub(crate) fn rust_code(text: &str) -> String {
    let mut code = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(c) = text[at..].chars().next() {
        let end = match lexeme_at(text.as_bytes(), at, Language::Rust) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end) | Lexeme::Literal(end))) => end,
            Ok(None) => {
                code.push(c);
                at += c.len_utf8();
                continue;
            }
            Err(_) => text.len(),
        };
        code.extend(text[at..end].bytes().map(|b| if b == b'\n' { '\n' } else { ' ' }));
        at = end;
    }
    code
}
