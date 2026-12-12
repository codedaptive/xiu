// Where a new use line goes in a file with none.

use super::rust_line_code::rust_line_code;

/// The line a new `use` goes after in a file with no `use`: after the leading inner block, since a `use` before
/// inner docs or a `#![...]` attribute breaks the build. `file_lines` are every line of the file, in order; only
/// their start is read. Scans from line 1 over constructs: a blank line, a `//` comment, a block comment (over
/// several lines too, nested `/* */` pairs inside it) and an inner attribute (over several lines too, closed on the
/// line whose code, as rust_line_code answers, ends with `]`; when it cannot judge the line, on the line where a
/// block comment opening after code ending with `]` closes). What follows a comment's `*/`
/// on its line is read as the start of a line, so constructs chain (`/* c */ #![deny(x)]`); any other code ends the
/// scan, after the line's constructs before it are counted. Answers the 1-based number of the last line of the last
/// construct with a `//!`, `/*!` or `#![` part; 0 when there is none, so the new line goes first. A construct the
/// lines end inside is not counted, since where it ends is not known.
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

// The 0-based index of the line holding the `*/` that closes the block comment whose text after `/*`, on line `at`,
// is `rest`, and the text after that `*/`. Block comments nest, so each `/*` inside needs its own `*/` first.
fn comment_close<'a>(lines: &[&'a str], at: usize, rest: &'a str) -> Option<(usize, &'a str)> {
    let mut depth = 1;
    for (end, text) in (at..).zip(std::iter::once(rest).chain(lines[at + 1..].iter().copied())) {
        let bytes = text.as_bytes();
        let mut i = 0;
        while i + 1 < bytes.len() {
            match &bytes[i..i + 2] {
                b"/*" => depth += 1,
                b"*/" => depth -= 1,
                _ => {
                    i += 1;
                    continue;
                }
            }
            i += 2;
            if depth == 0 {
                return Some((end, &text[i..]));
            }
        }
    }
    None
}

// The end of the inner attribute `first` opens on line `at`, as construct_end answers it.
fn attribute_end<'a>(lines: &[&'a str], at: usize, first: &'a str) -> Option<(usize, bool, bool)> {
    let following = lines[at + 1..].iter().copied();
    for (end, line) in (at..).zip(std::iter::once(first).chain(following)) {
        match rust_line_code(line) {
            Some(code) if code.ends_with(']') => return Some((end, true, false)),
            Some(_) => continue,
            None => {}
        }
        // rust_line_code cannot judge the line (a block comment opens or a stray `*/` closes on it): the attribute
        // closes here when the code before the first `/*` from the left that opens a comment ends with `]`, and the
        // comment is followed to its close. A closed `/**/` added after the code before a `/*` is dropped only when
        // that `/*` is outside a string, so a `/*` inside one is passed over.
        let mut opens = line.match_indices("/*").map(|(open, _)| open);
        if let Some(open) = opens.find(|&open| ends_attribute(&format!("{}/**/", &line[..open]))) {
            return construct_end(lines, end, &line[open..]).map(|(end, _, stop)| (end, true, stop));
        }
    }
    None
}

// Whether `line`'s code ends with `]`; a line rust_line_code cannot judge alone ends nothing.
fn ends_attribute(line: &str) -> bool {
    rust_line_code(line).is_some_and(|code| code.ends_with(']'))
}
