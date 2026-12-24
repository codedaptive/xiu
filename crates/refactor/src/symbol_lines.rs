use crate::block_comment_close::block_comment_close;
use crate::comment_end::comment_end;
use crate::identifier_byte::identifier_byte;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::symbol_run::run_range;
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
    let dollar = matches!(language, "typescript" | "tsx" | "javascript" | "jsx");
    let language = match language {
        "rust" => Some(Language::Rust),
        "python" => Some(Language::Python),
        "swift" => Some(Language::Swift),
        "typescript" | "tsx" => Some(Language::TypeScript),
        "go" => Some(Language::Go),
        _ => None,
    };
    if !only_modifiers(lines[start_line - 1], start_col, language, hash_comment, dollar) {
        return Err(SymbolLinesRefusal::OtherCode { line: start_line });
    }
    let last = lines[end_line - 1].as_bytes();
    if !only_comments(&last[end_col.min(last.len())..], language, hash_comment) {
        return Err(SymbolLinesRefusal::OtherCode { line: end_line });
    }
    run_range(&lines, start_line, end_line, language)
}

fn only_modifiers(line: &str, column: usize, language: Option<Language>, hash_comment: bool, dollar: bool) -> bool {
    let end = column.min(line.len());
    let valid = |bytes: &[u8]| {
        bytes.iter().all(|&b| {
            identifier_byte(b) || (dollar && b == b'$') || matches!(b, b'(' | b')') || b.is_ascii_whitespace()
        })
    };
    if matches!(language, Some(Language::Rust | Language::Swift)) {
        let mut text = std::borrow::Cow::Borrowed(&line[..line.ceil_char_boundary(end)]);
        let Some(ranges) = comment_ranges(text.as_bytes(), language) else { return false };
        for r in ranges {
            text.to_mut().replace_range(r.clone(), &" ".repeat(r.len()));
        }
        let rest = if language == Some(Language::Swift) {
            crate::after_swift_attributes(&text)
        } else {
            crate::after_outer_attributes(&text)
        };
        return valid(rest.as_bytes());
    }
    let mut lead = std::borrow::Cow::Borrowed(&line.as_bytes()[..end]);
    if hash_comment || matches!(language, Some(Language::Python)) { return valid(&lead); }
    let Some(ranges) = comment_ranges(&lead, None) else { return false };
    for r in ranges { lead.to_mut()[r].fill(b' '); }
    valid(&lead)
}

fn comment_ranges(lead: &[u8], language: Option<Language>) -> Option<Vec<std::ops::Range<usize>>> {
    let mut ranges = Vec::new();
    let mut at = 0;
    while at < lead.len() {
        let end = if let Some(lang) = language {
            match lexeme_at(lead, at, lang) {
                Ok(Some(Lexeme::BlockComment(end))) => end,
                Ok(Some(Lexeme::Literal(end))) => { at = end; continue; }
                Ok(None) => { at += 1; continue; }
                _ => return None,
            }
        } else {
            let Some(offset) = lead[at..].windows(2).position(|pair| pair == b"/*") else { break };
            at += offset;
            at + 2 + comment_end(&lead[at + 2..])?
        };
        ranges.push(at..end);
        at = end;
    }
    Some(ranges)
}

fn only_comments(trail: &[u8], language: Option<Language>, hash_comment: bool) -> bool {
    let Some(language @ (Language::Rust | Language::Python)) = language else {
        return match trail.trim_ascii_start() {
            [] | [b'/', b'/', ..] => true,
            [b'#', ..] => hash_comment,
            [b'/', b'*', rest @ ..] => match language {
                Some(Language::Swift) => block_comment_close(rest, 1).ok(),
                _ => comment_end(rest),
            }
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
