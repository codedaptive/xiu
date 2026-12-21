use crate::attribute_close::attribute_close;
use crate::block_comment_close::block_comment_close;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::unclosed::Unclosed;

pub(crate) fn rust_insert_after(file_lines: &[&str]) -> usize {
    let mut last = 0;
    let mut at = 0;
    while let Some(line) = file_lines.get(at) {
        let Some((end, inner, stop)) = construct_end(file_lines, at, line) else {
            return last;
        };
        if inner {
            last = end + 1;
        }
        if stop {
            return last;
        }
        at = end + 1;
    }
    last
}

// The 0-based index of the last line of the construct `text`, on line `at`, starts when read as the start of a line,
// whether it is inner, and whether other code follows it there, which ends the scan; other code alone answers line
// `at`, not inner, stop. None when the lines run out inside the construct.
fn construct_end<'a>(lines: &[&'a str], at: usize, text: &'a str) -> Option<(usize, bool, bool)> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("/*") {
        let (end, after) = comment_close(lines, at, rest)?;
        let (end, inner, stop) = construct_end(lines, end, after)?;
        return Some((end, inner || rest.starts_with('!'), stop));
    }
    if text.starts_with("#![") {
        return attribute_end(lines, at, text);
    }
    let construct = text.is_empty() || text.starts_with("//");
    Some((at, text.starts_with("//!"), !construct))
}

fn comment_close<'a>(lines: &[&'a str], at: usize, rest: &'a str) -> Option<(usize, &'a str)> {
    let mut depth = 1;
    for (end, text) in (at..).zip(std::iter::once(rest).chain(lines[at + 1..].iter().copied())) {
        match block_comment_close(text.as_bytes(), depth) {
            Ok(i) => return Some((end, &text[i..])),
            Err(d) => depth = d,
        }
    }
    None
}

fn attribute_end(lines: &[&str], at: usize, first: &str) -> Option<(usize, bool, bool)> {
    let (mut depth, mut comment) = (1, 0);
    let following = lines[at + 1..].iter().copied();
    for (end, line) in (at..).zip(std::iter::once(first.strip_prefix("#![")?).chain(following)) {
        match attribute_line(line, depth, comment) {
            Ok(close) => return construct_end(lines, end, &line[close..]).map(|(end, _, stop)| (end, true, stop)),
            Err(carry) => (depth, comment) = carry,
        }
    }
    None
}

fn attribute_line(line: &str, mut depth: usize, comment: usize) -> Result<usize, (usize, usize)> {
    let bytes = line.as_bytes();
    let mut start = if comment > 0 {
        block_comment_close(bytes, comment).map_err(|remaining| (depth, remaining))?
    } else {
        0
    };
    let mut at = start;
    while let Some(c) = line[at..].chars().next() {
        let next = match lexeme_at(bytes, at, Language::Rust) {
            Ok(Some(Lexeme::Literal(end))) => {
                at = end;
                continue;
            }
            Ok(None) => {
                at += c.len_utf8();
                continue;
            }
            Ok(Some(Lexeme::LineComment(_))) | Err(Unclosed::Literal) => break,
            Ok(Some(Lexeme::BlockComment(end))) => Ok(end),
            Err(Unclosed::BlockComment(remaining)) => Err(remaining),
        };
        match attribute_close(&line[start..at], depth) {
            Ok(close) => return Ok(start + close),
            Err(remaining) => depth = remaining,
        }
        start = next.map_err(|remaining| (depth, remaining))?;
        at = start;
    }
    attribute_close(&line[start..at], depth).map(|close| start + close).map_err(|remaining| (remaining, 0))
}
