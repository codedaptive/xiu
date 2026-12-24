use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::symbol_run::{LineKind, classify_line, closes_unopened};
use crate::{SymbolLineRange, SymbolLinesRefusal};

pub fn symbol_lines(
    content: &[u8],
    start_line: usize,
    end_line: usize,
    start_col: usize,
    end_col: usize,
    language: &str,
) -> Result<SymbolLineRange, SymbolLinesRefusal> {
    let text = String::from_utf8_lossy(content);
    let lines: Vec<_> = text.split_inclusive('\n').map(|raw| {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        line.strip_suffix('\r').unwrap_or(line)
    }).collect();
    if start_line == 0 || end_line < start_line || end_line > lines.len() {
        return Err(SymbolLinesRefusal::OutsideFile { start_line, end_line, line_count: lines.len() });
    }
    let raw_line = |line: usize| content.split(|&b| b == b'\n').nth(line - 1).unwrap_or_default();
    let start_col = crate::lossy_column(raw_line(start_line), start_col);
    let end_col = crate::lossy_column(raw_line(end_line), end_col);
    let hash_comment = matches!(language, "ruby" | "r" | "yaml" | "properties");
    let language = match language {
        "rust" => Some(Language::Rust),
        "python" => Some(Language::Python),
        _ => None,
    };
    if !only_modifiers(lines[start_line - 1], start_col, language, hash_comment) {
        return Err(SymbolLinesRefusal::OtherCode { line: start_line });
    }
    let last = lines[end_line - 1].as_bytes();
    if !only_comments(&last[end_col.min(last.len())..], language, hash_comment) {
        return Err(SymbolLinesRefusal::OtherCode { line: end_line });
    }
    run_range(&lines, start_line, end_line, language)
}

fn only_modifiers(line: &str, column: usize, language: Option<Language>, hash_comment: bool) -> bool {
    let end = column.min(line.len());
    let rust = matches!(language, Some(Language::Rust));
    let end = if rust { line.ceil_char_boundary(end) } else { end };
    let mut lead = std::borrow::Cow::Borrowed(&line.as_bytes()[..end]);
    if !hash_comment && !matches!(language, Some(Language::Python)) && !blank_comments(&mut lead, rust) {
        return false;
    }
    let bytes = if rust {
        let Ok(text) = std::str::from_utf8(&lead) else { return false };
        crate::after_outer_attributes(text).as_bytes()
    } else {
        &*lead
    };
    bytes.iter().all(|&b| identifier_byte(b) || matches!(b, b'(' | b')') || b.is_ascii_whitespace())
}

fn blank_comments(lead: &mut std::borrow::Cow<'_, [u8]>, rust: bool) -> bool {
    let mut at = 0;
    while at < lead.len() {
        let end = if rust {
            match lexeme_at(lead, at, Language::Rust) {
                Ok(Some(Lexeme::BlockComment(end))) => end,
                Ok(Some(Lexeme::Literal(end))) => { at = end; continue; }
                Ok(None) => { at += 1; continue; }
                _ => return false,
            }
        } else if let Some(rest) = lead[at..].strip_prefix(b"/*") {
            let Some(end) = comment_end(rest) else { return false };
            at + 2 + end
        } else {
            at += 1;
            continue;
        };
        lead.to_mut()[at..end].fill(b' ');
        at = end;
    }
    true
}

fn comment_end(rest: &[u8]) -> Option<usize> {
    rest.windows(2).position(|pair| pair == b"*/").map(|i| i + 2)
}

fn only_comments(trail: &[u8], language: Option<Language>, hash_comment: bool) -> bool {
    let Some(language) = language else {
        return match trail.trim_ascii_start() {
            [] | [b'/', b'/', ..] => true,
            [b'#', ..] => hash_comment,
            [b'/', b'*', rest @ ..] => comment_end(rest)
                .is_some_and(|end| rest[end..].trim_ascii().is_empty()),
            _ => false,
        };
    };
    let mut at = 0;
    while at < trail.len() {
        if trail[at].is_ascii_whitespace() {
            at += 1;
            continue;
        }
        match lexeme_at(trail, at, language) {
            Ok(Some(Lexeme::LineComment(_))) => return true,
            Ok(Some(Lexeme::BlockComment(end))) => at = end,
            _ => return false,
        }
    }
    true
}

fn run_range(
    lines: &[&str],
    start_line: usize,
    end_line: usize,
    language: Option<Language>,
) -> Result<SymbolLineRange, SymbolLinesRefusal> {
    let mut first = start_line;
    for line in (1..start_line).rev() {
        match classify_line(lines[line - 1], language) {
            LineKind::Run if line + 1 == first => first = line,
            LineKind::Blank | LineKind::Comment => continue,
            LineKind::Run => return Err(SymbolLinesRefusal::PartedRun { line }),
            LineKind::BlockComment => return Err(SymbolLinesRefusal::BlockComment { line }),
            LineKind::Unreadable => return Err(SymbolLinesRefusal::Unreadable { line }),
            LineKind::Code(code) => {
                check_code(&code, language, line)?;
                break;
            }
        }
    }
    Ok(SymbolLineRange { start_line: first, end_line })
}

fn check_code(code: &str, language: Option<Language>, line: usize) -> Result<(), SymbolLinesRefusal> {
    match language {
        Some(Language::Rust) if code.starts_with("#[") => return Err(SymbolLinesRefusal::PartedRun { line }),
        None if code.starts_with(['@', '[']) || code.starts_with("#[") => {
            return Err(SymbolLinesRefusal::Annotation { line });
        }
        _ => {}
    }
    if closes_unopened(code, language) == Some(true) {
        return Err(SymbolLinesRefusal::MultiLineAttribute { line });
    }
    Ok(())
}
