use crate::language::Language;
use crate::line_comment_start::line_comment_start;

pub(crate) fn python_code_end(line: &str) -> usize {
    line_comment_start(line, Language::Python).unwrap_or(line.len())
}
