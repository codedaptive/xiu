// Where a new use line goes in a file with none.

use super::rust_line_code::rust_line_code;

/// The line a new `use` goes after in a file with no `use`: after the leading inner block, since a `use` before
/// inner docs or a `#![...]` attribute breaks the build. `file_lines` are every line of the file, in order; only
/// their start is read. Scans from line 1 over constructs: a blank line, a `//` comment, a block comment (over
/// several lines too) and an inner attribute (over several lines too, closed on the line whose code, as
/// rust_line_code answers, ends with `]`, or whose code before a block comment opening there does). What follows a
/// comment's `*/` on its line is read as the start of a line, so constructs chain (`/* c */ #![deny(x)]`); any
/// other code ends the scan. Answers the 1-based number of the last line of the last construct with a `//!`,
/// `/*!` or `#![` part; 0 when there is none, so the new line goes first. A construct the lines end inside is not
/// counted, since where it ends is not known.
pub(crate) fn rust_insert_after(file_lines: &[&str]) -> usize {
    let mut last = 0;
    let mut at = 0;
    while let Some(line) = file_lines.get(at) {
        let Some((end, inner)) = construct_end(file_lines, at, line) else {
            return last;
        };
        if inner {
            last = end + 1;
        }
        at = end + 1;
    }
    last
}

// The 0-based index of the last line of the construct `text`, on line `at`, starts when read as the start of a line,
// and whether it is inner; None when it holds other code or the lines run out inside it.
fn construct_end<'a>(lines: &[&'a str], at: usize, text: &'a str) -> Option<(usize, bool)> {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix("/*") {
        let (end, after) = comment_close(lines, at, rest)?;
        let (end, inner) = construct_end(lines, end, after)?;
        return Some((end, inner || rest.starts_with('!')));
    }
    if text.starts_with("#![") {
        return attribute_end(lines, at, text);
    }
    (text.is_empty() || text.starts_with("//")).then_some((at, text.starts_with("//!")))
}

// The 0-based index of the line holding the `*/` that closes the block comment whose text after `/*`, on line `at`,
// is `rest`, and the text after that `*/`.
fn comment_close<'a>(lines: &[&'a str], at: usize, rest: &'a str) -> Option<(usize, &'a str)> {
    if let Some((_, after)) = rest.split_once("*/") {
        return Some((at, after));
    }
    (at + 1..lines.len()).find_map(|end| lines[end].split_once("*/").map(|(_, after)| (end, after)))
}

// The end of the inner attribute `first` opens on line `at`, as construct_end answers it.
fn attribute_end<'a>(lines: &[&'a str], at: usize, first: &'a str) -> Option<(usize, bool)> {
    let following = lines[at + 1..].iter().copied();
    for (end, line) in (at..).zip(std::iter::once(first).chain(following)) {
        if ends_attribute(line) {
            return Some((end, true));
        }
        // A block comment opening after the `]` hides the line's code: judge the code before it, then follow it.
        if let Some(open) = line.rfind("/*").filter(|&open| ends_attribute(&line[..open])) {
            return construct_end(lines, end, &line[open..]).map(|(end, _)| (end, true));
        }
    }
    None
}

// Whether `line`'s code ends with `]`; a line rust_line_code cannot judge alone ends nothing.
fn ends_attribute(line: &str) -> bool {
    rust_line_code(line).is_some_and(|code| code.ends_with(']'))
}
