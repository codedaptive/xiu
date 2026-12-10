// The code of one Rust line, its comments left out.

/// The code of `line` with its comments left out, trimmed, read in one scan from the left: a `//` outside a string
/// ends the code; a `/* ... */` outside a string closed on the line is dropped and the scan goes on after it. A
/// string is a `"..."` literal with `\` escapes, and a `'"'` char literal is skipped whole, so a `//`, `/*` or `]`
/// inside either is code; a line that ends inside a string keeps the rest as code. Raw strings are not read: the
/// attribute and use lines this judges carry none. A line that is only a comment, or blank, answers `Some("")`.
/// `None` when the line cannot be judged alone: a `/*` outside a string not closed on the line opens a block comment
/// over several lines, and a `*/` outside a comment closes one opened above (nested block comments land here too).
pub(crate) fn rust_line_code(line: &str) -> Option<String> {
    let mut code = String::new();
    let mut rest = line;
    while let Some(c) = rest.chars().next() {
        if rest.starts_with("//") {
            break;
        }
        if let Some(after) = rest.strip_prefix("/*") {
            rest = &after[after.find("*/")? + 2..];
            continue;
        }
        if rest.starts_with("*/") {
            return None;
        }
        let len = match c {
            '"' => string_len(rest),
            '\'' if rest.starts_with("'\"'") => 3,
            _ => c.len_utf8(),
        };
        code.push_str(&rest[..len]);
        rest = &rest[len..];
    }
    Some(code.trim().to_string())
}

// The byte length of the string literal `text` opens, through its closing quote; all of `text` when the line ends
// inside it.
fn string_len(text: &str) -> usize {
    let mut escaped = false;
    for (at, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return at + 1,
            _ => {}
        }
    }
    text.len()
}
