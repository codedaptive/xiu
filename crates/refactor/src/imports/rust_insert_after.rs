// Where a new use line goes in a file with none.

/// The line a new `use` goes after in a file with no `use`: after the leading inner block, since a `use` before
/// inner docs or a `#![...]` attribute breaks the build. `file_lines` are every line of the file, in order; only
/// their start is read. Scans from line 1 over blank lines, `//` comments (`//!` included), `/* ... */` and
/// `/*! ... */` block comments (possibly over several lines) and `#![ ... ]` inner attributes (possibly over several
/// lines, ending at the first line whose last `]` is followed only by whitespace or a `//` comment), and stops at
/// the first other line. Answers the 1-based number of the last line that was part of a `//!` line, a
/// `/*! */` block or a `#![...]` attribute; 0 when there is none, so the new line goes first. Running out of lines
/// ends the scan; a block or attribute the lines end inside is not counted, since where it ends is not known.
pub(crate) fn rust_insert_after(file_lines: &[&str]) -> usize {
    let mut last = 0;
    let mut at = 0;
    while let Some(line) = file_lines.get(at) {
        let line = line.trim();
        let end = if let Some(rest) = line.strip_prefix("/*") {
            block_end(file_lines, at, |l| l.contains("*/"), rest)
        } else if line.starts_with("#![") {
            block_end(file_lines, at, closes_attribute, line)
        } else if line.is_empty() || line.starts_with("//") {
            Some(at)
        } else {
            None
        };
        let Some(end) = end else {
            return last;
        };
        if line.starts_with("//!") || line.starts_with("/*!") || line.starts_with("#![") {
            last = end + 1;
        }
        at = end + 1;
    }
    last
}

// The 0-based index of the line that closes a construct opened at `start`; `first` is the opening line's text (after
// the `/*` for a block comment), the part the close may sit in. None when the lines run out first.
fn block_end(
    lines: &[&str],
    start: usize,
    closes: impl Fn(&str) -> bool,
    first: &str,
) -> Option<usize> {
    if closes(first) {
        return Some(start);
    }
    (start + 1..lines.len()).find(|&at| closes(lines[at]))
}

// Whether `line` closes an inner attribute: its last `]` is followed only by whitespace, or whitespace and a `//`
// comment. The last `]`, not the first `//`, since a `//` can sit inside an attribute's string (`"http://x"`).
fn closes_attribute(line: &str) -> bool {
    let rest = line.rfind(']').map(|at| line[at + 1..].trim_start());
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with("//"))
}
