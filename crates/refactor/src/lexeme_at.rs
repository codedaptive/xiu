use crate::block_comment_close::block_comment_close;
use crate::comment_end::comment_end;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::skip_literal::skip_literal;
use crate::unclosed::Unclosed;

pub(crate) fn lexeme_at(text: &[u8], at: usize, language: Language) -> Result<Option<Lexeme>, Unclosed> {
    match (language, text.get(at..)) {
        (Language::Rust | Language::Swift | Language::TypeScript | Language::Go, Some([b'/', b'/', ..]))
        | (Language::Python, Some([b'#', ..])) => {
            let end = (at..text.len()).find(|&i| matches!(text[i], b'\r' | b'\n')).unwrap_or(text.len());
            Ok(Some(Lexeme::LineComment(end)))
        }
        (Language::Rust | Language::Swift, Some([b'/', b'*', rest @ ..])) => block_comment_close(rest, 1)
            .map(|i| Some(Lexeme::BlockComment(at + 2 + i)))
            .map_err(Unclosed::BlockComment),
        (Language::TypeScript | Language::Go, Some([b'/', b'*', rest @ ..])) => comment_end(rest)
            .map(|i| Some(Lexeme::BlockComment(at + 2 + i)))
            .ok_or(Unclosed::BlockComment(1)),
        _ => skip_literal(text, at, language)
            .map(|end| end.map(Lexeme::Literal))
            .map_err(|_| Unclosed::Literal),
    }
}
