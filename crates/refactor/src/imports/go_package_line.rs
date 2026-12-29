use super::ImportRefusal;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;

pub(crate) fn go_package_line(file_lines: &[&str]) -> Result<usize, ImportRefusal> {
    let text = file_lines.join("\n");
    let bytes = text.as_bytes();
    let mut at = 0;
    while at < bytes.len() {
        match lexeme_at(bytes, at, Language::Go) {
            Ok(Some(Lexeme::LineComment(end) | Lexeme::BlockComment(end))) => at = end,
            Ok(None) if bytes[at].is_ascii_whitespace() => at += 1,
            _ => break,
        }
    }
    bytes[at..]
        .starts_with(b"package")
        .then(|| bytes[..at].iter().filter(|&&byte| byte == b'\n').count() + 1)
        .ok_or(ImportRefusal::UnsafeMove { form: "a Go file with no package clause" })
}
