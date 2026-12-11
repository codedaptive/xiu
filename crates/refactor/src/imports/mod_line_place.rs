// Where a new mod line goes in a parent module file.

use super::TargetRefusal;
use super::rust_insert_after::rust_insert_after;
use super::rust_line_code::rust_line_code;

/// The 1-based line a new `mod <name>;` goes after in the parent module file `parent_lines` (every line, in order);
/// 0 puts it before the first line. Each line is judged by its code as rust_line_code answers. A line it cannot
/// judge that opens a `/*` not closed on the line starts a block comment, and every line through the next one
/// holding `*/` is skipped. Brace depth counts each `{` and `}` in the code outside `"..."` strings and the char
/// literals `'{'`, `'}'`, `'"'` and `'\"'`. At depth 0, a line is a module declaration when its code, after any outer attributes
/// (`#[...]`) and a visibility (`pub`, `pub(...)`), is `mod <ident>` then `;` (a file module) or `{` (an inline
/// block). The answer is the last top-level file module's line, so attribute lines above it stay with it; inline
/// blocks and what is inside them never count. With none, the answer is rust_insert_after's, after the inner block.
/// A declaration of `name` itself, file module or inline block, is refused as a clash at its line, the first one.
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

// The change in brace depth across `code`: +1 per `{`, -1 per `}`, outside `"..."` strings (with `\` escapes) and
// the char literals `'{'`, `'}'`, `'"'` and `'\"'`.
fn brace_change(code: &str) -> isize {
    let mut change = 0;
    let mut chars = code.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => skip_string(&mut chars),
            '\'' if matches!(chars.as_str().as_bytes(), [b'{' | b'}' | b'"', b'\'', ..]) => {
                chars.nth(1);
            }
            '\'' if matches!(chars.as_str().as_bytes(), [b'\\', b'"', b'\'', ..]) => {
                chars.nth(2);
            }
            '{' => change += 1,
            '}' => change -= 1,
            _ => {}
        }
    }
    change
}

// Advances `chars` past the closing quote of the string literal just opened, or to the end of the code.
fn skip_string(chars: &mut std::str::Chars<'_>) {
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '"' => return,
            _ => {}
        }
    }
}
