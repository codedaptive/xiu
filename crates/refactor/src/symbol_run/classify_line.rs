use crate::attribute_line::AttributeLine;
use crate::language::Language;
use crate::outer_attribute_line::outer_attribute_line;
use super::{LineKind, closes_unopened, decorator_line, line_code, odd_count};

pub(crate) fn classify_line(line: &str, language: Option<Language>) -> LineKind {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return LineKind::Blank;
    }
    match language {
        Some(Language::Rust) => return rust_kind(trimmed),
        Some(Language::Swift) => return swift_kind(trimmed),
        Some(Language::Go) => return go_kind(trimmed),
        Some(Language::TypeScript) => return code_kind(trimmed, Language::TypeScript),
        _ => {}
    }
    match line_code(trimmed, language) {
        None => LineKind::Unreadable,
        Some(code) if code.is_empty() => LineKind::Comment,
        Some(code) if language == Some(Language::Python) && code.starts_with('@') => LineKind::Run,
        Some(code) => LineKind::Code(code),
    }
}

fn rust_kind(line: &str) -> LineKind {
    if doc_line(line) {
        return LineKind::Run;
    }
    if line.starts_with("/*!")
        || (line.starts_with("/**") && !line.starts_with("/**/") && !line.starts_with("/***"))
    {
        return LineKind::BlockComment;
    }
    code_kind(line, Language::Rust)
}

fn swift_kind(line: &str) -> LineKind {
    let kind = if doc_line(line) { LineKind::Run } else { code_kind(line, Language::Swift) };
    check_string_tail(line, kind, "\"\"\"")
}

fn go_kind(line: &str) -> LineKind {
    let kind = if line.starts_with("//") { LineKind::Run } else { code_kind(line, Language::Go) };
    check_string_tail(line, kind, "`")
}

fn check_string_tail(line: &str, kind: LineKind, delimiter: &str) -> LineKind {
    if matches!(kind, LineKind::Run | LineKind::Comment) && odd_count(line, delimiter) {
        return LineKind::Unreadable;
    }
    kind
}

fn doc_line(line: &str) -> bool {
    line.starts_with("///") && !line.starts_with("////")
}

fn code_kind(line: &str, language: Language) -> LineKind {
    let Some(code) = line_code(line, Some(language)) else {
        return LineKind::BlockComment;
    };
    if code.is_empty() {
        return LineKind::Comment;
    }
    if closes_unopened(&code, Some(language)).is_none() {
        return LineKind::Unreadable;
    }
    let whole = match language {
        Language::Rust => outer_attribute_line(&code) == AttributeLine::Whole,
        Language::Swift => code.starts_with('@') && crate::after_swift_attributes(&code).is_empty(),
        _ => false,
    };
    if whole {
        return LineKind::Run;
    }
    if language == Language::TypeScript && decorator_line(&code) {
        return LineKind::Run;
    }
    LineKind::Code(code)
}
