use crate::language::Language;
use crate::lexeme_line_code::lexeme_line_code;
use crate::line_comment_start::line_comment_start;

pub(crate) fn line_code(line: &str, language: Option<Language>) -> Option<String> {
    match language {
        Some(lang @ (Language::Rust | Language::Swift | Language::TypeScript | Language::Go)) => lexeme_line_code(line, lang),
        None => Some(line.trim().to_owned()),
        Some(Language::Python) => line_comment_start(line, Language::Python)
            .ok()
            .map(|end| line[..end].trim().to_owned()),
    }
}
