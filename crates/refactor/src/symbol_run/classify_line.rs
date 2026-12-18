use crate::language::Language;
use crate::rust_line_code::rust_line_code;
use super::{LineKind, closes_unopened, line_code};

pub(crate) fn classify_line(line: &str, language: Option<Language>) -> LineKind {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return LineKind::Blank;
    }
    if language == Some(Language::Rust) {
        return rust_kind(trimmed);
    }
    match line_code(trimmed, language) {
        None => LineKind::Unreadable,
        Some(code) if code.is_empty() => LineKind::Comment,
        Some(code) if language == Some(Language::Python) && code.starts_with('@') => LineKind::Run,
        Some(code) => LineKind::Code(code),
    }
}

fn rust_kind(line: &str) -> LineKind {
    if line.starts_with("///") && !line.starts_with("////") {
        return LineKind::Run;
    }
    if line.starts_with("/*!")
        || (line.starts_with("/**") && !line.starts_with("/**/") && !line.starts_with("/***"))
    {
        return LineKind::BlockComment;
    }
    let Some(code) = rust_line_code(line) else {
        return LineKind::BlockComment;
    };
    if code.is_empty() {
        return LineKind::Comment;
    }
    if closes_unopened(&code, Some(Language::Rust)).is_none() {
        return LineKind::Unreadable;
    }
    if let Some(body) = code.strip_prefix("#[") {
        if body.ends_with(']') && closes_unopened(body, Some(Language::Rust)) == Some(true) {
            return LineKind::Run;
        }
    }
    LineKind::Code(code)
}
