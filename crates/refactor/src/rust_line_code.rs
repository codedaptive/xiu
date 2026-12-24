use crate::language::Language;
use crate::lexeme_line_code::lexeme_line_code;

pub(crate) fn rust_line_code(line: &str) -> Option<String> {
    lexeme_line_code(line, Language::Rust)
}
