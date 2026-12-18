use super::TargetRefusal;
use super::rust_insert_after::rust_insert_after;
use crate::after_outer_attributes;
use crate::block_comment_close::block_comment_close;
use crate::language::Language;
use crate::lexeme::Lexeme;
use crate::lexeme_at::lexeme_at;
use crate::rust_line_code::rust_line_code;
use crate::skip_literal::skip_literal;
use crate::unclosed::Unclosed;

pub(crate) fn mod_line_place(name: &str, parent_lines: &[&str]) -> Result<usize, TargetRefusal> {
    let mut depth = 0isize;
    let mut comment_depth = 0;
    let mut last = None;
    for (at, line) in parent_lines.iter().enumerate() {
        let Some(code) = module_line_code(line, &mut comment_depth) else {
            continue;
        };
        let declared = if depth == 0 { mod_declaration(&code) } else { None };
        depth += brace_change(&code);
        match declared {
            Some((ident, _)) if ident == name => {
                return Err(TargetRefusal::ModClash { line: at + 1, name: name.to_string() });
            }
            Some((_, true)) => last = Some(at + 1),
            _ => {}
        }
    }
    Ok(last.unwrap_or_else(|| rust_insert_after(parent_lines)))
}

fn module_line_code(mut line: &str, depth: &mut usize) -> Option<String> {
    if *depth > 0 {
        match block_comment_close(line.as_bytes(), *depth) {
            Ok(end) => {
                *depth = 0;
                line = &line[end..];
            }
            Err(d) => {
                *depth = d;
                return None;
            }
        }
    }
    let code = rust_line_code(line);
    if code.is_none() {
        *depth = open_comment_depth(line.as_bytes());
    }
    code
}

fn open_comment_depth(bytes: &[u8]) -> usize {
    let mut at = 0;
    while at < bytes.len() {
        match lexeme_at(bytes, at, Language::Rust) {
            Err(Unclosed::BlockComment(depth)) => return depth,
            Ok(Some(Lexeme::Literal(end) | Lexeme::BlockComment(end))) => at = end,
            Ok(None) if !bytes[at..].starts_with(b"*/") => at += 1,
            _ => break,
        }
    }
    0
}

fn mod_declaration(code: &str) -> Option<(&str, bool)> {
    let rest = strip_visibility(after_outer_attributes(code));
    let rest = rest.strip_prefix("mod")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let rest = rest.trim_start();
    let end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_')).unwrap_or(rest.len());
    let (ident, after) = rest.split_at(end);
    match after.trim_start().chars().next() {
        Some(';') if !ident.is_empty() => Some((ident, true)),
        Some('{') if !ident.is_empty() => Some((ident, false)),
        _ => None,
    }
}

fn strip_visibility(code: &str) -> &str {
    let Some(rest) = code.strip_prefix("pub") else {
        return code;
    };
    if let Some(inner) = rest.strip_prefix('(') {
        return inner.find(')').map_or(code, |close| inner[close + 1..].trim_start());
    }
    if rest.starts_with(char::is_whitespace) {
        return rest.trim_start();
    }
    code
}

fn brace_change(code: &str) -> isize {
    let bytes = code.as_bytes();
    let mut change = 0;
    let mut at = 0;
    while at < bytes.len() {
        match skip_literal(bytes, at, Language::Rust) {
            Ok(Some(end)) => {
                at = end;
                continue;
            }
            Err(()) => return change,
            Ok(None) => {}
        }
        match bytes[at] {
            b'{' => change += 1,
            b'}' => change -= 1,
            _ => {}
        }
        at += 1;
    }
    change
}
