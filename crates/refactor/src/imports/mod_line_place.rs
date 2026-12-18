use super::TargetRefusal;
use super::rust_insert_after::rust_insert_after;
use crate::rust_line_code::rust_line_code;
use crate::language::Language;
use crate::skip_literal::skip_literal;

pub(crate) fn mod_line_place(name: &str, parent_lines: &[&str]) -> Result<usize, TargetRefusal> {
    let mut depth = 0isize;
    let mut in_block_comment = false;
    let mut last = None;
    for (at, line) in parent_lines.iter().enumerate() {
        if in_block_comment {
            in_block_comment = !line.contains("*/");
            continue;
        }
        let Some(code) = rust_line_code(line) else {
            in_block_comment = opens_block_comment(line);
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

// Whether `line`, which rust_line_code cannot judge alone, opens a block comment it does not close: its last `/*`
// comes after its last `*/`. A line that only closes one opened above (`a /* b */ c */`) opens none.
fn opens_block_comment(line: &str) -> bool {
    match (line.rfind("/*"), line.rfind("*/")) {
        (Some(open), Some(close)) => open > close,
        (open, _) => open.is_some(),
    }
}

// The declared module's name, and whether it is a file module (`;`) rather than an inline block (`{`), when `code`
// is a module declaration after its outer attributes and visibility.
fn mod_declaration(code: &str) -> Option<(&str, bool)> {
    let rest = strip_visibility(strip_attributes(code)?);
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

// `code` after its leading outer attributes (`#[...]`, brackets matched), trimmed; None when one is not closed.
fn strip_attributes(code: &str) -> Option<&str> {
    let mut rest = code.trim_start();
    while rest.starts_with("#[") {
        let mut depth = 0usize;
        let close = rest.char_indices().find_map(|(at, c)| {
            match c {
                '[' => depth += 1,
                ']' => depth -= 1,
                _ => {}
            }
            (c == ']' && depth == 0).then_some(at)
        })?;
        rest = rest[close + 1..].trim_start();
    }
    Some(rest)
}

// `code` after a leading `pub` or `pub(...)`, trimmed; `code` itself when it has none.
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
