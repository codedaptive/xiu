// Where a new use line goes in a file with none.

use super::rust_line_code::rust_line_code;

/// The line a new `use` goes after in a file with no `use`: after the leading inner block, since a `use` before
/// inner docs or a `#![...]` attribute breaks the build. `file_lines` are every line of the file, in order; only
/// their start is read. Scans from line 1 over blank lines, `//` comments (`//!` included), `/* ... */` and
/// `/*! ... */` block comments (possibly over several lines) and `#![ ... ]` inner attributes (possibly over several
/// lines, ending at the first line whose code, as rust_line_code answers, ends with `]`), and stops at
/// the first other line. An inner attribute may start on the line a block comment closes on, after its `*/`
/// (`/* c */ #![deny(x)]`). Answers the 1-based number of the last line that was part of a `//!` line, a
/// `/*! */` block or a `#![...]` attribute; 0 when there is none, so the new line goes first. Running out of lines
/// ends the scan; a block or attribute the lines end inside is not counted, since where it ends is not known.
pub(crate) fn rust_insert_after(file_lines: &[&str]) -> usize {
    let mut last = 0;
    let mut at = 0;
    while let Some(line) = file_lines.get(at) {
        let Some((end, inner)) = construct_end(file_lines, at, line.trim()) else {
            return last;
        };
        if inner {
            last = end + 1;
        }
        at = end + 1;
    }
    last
}

// The 0-based index of the last line of the construct `line` (line `at`, trimmed) starts, and whether the construct
// is part of the inner block; None when the line is other code or the lines run out inside the construct.
fn construct_end(lines: &[&str], at: usize, line: &str) -> Option<(usize, bool)> {
    if let Some(rest) = line.strip_prefix("/*") {
        let end = block_end(lines, at, |l| l.contains("*/"), rest)?;
        let closing = if end == at { rest } else { lines[end] };
        let after = closing.split_once("*/").map_or("", |(_, after)| after).trim_start();
        if after.starts_with("#![") {
            return Some((attribute_end(lines, end, after)?, true));
        }
        return Some((end, line.starts_with("/*!")));
    }
    if line.starts_with("#![") {
        return Some((attribute_end(lines, at, line)?, true));
    }
    (line.is_empty() || line.starts_with("//")).then_some((at, line.starts_with("//!")))
}

// The 0-based index of the line that closes the inner attribute opened at `start`, `first` being its text there.
fn attribute_end(lines: &[&str], start: usize, first: &str) -> Option<usize> {
    // A line opening or closing a block comment over several lines has no code to judge: it closes nothing.
    block_end(lines, start, |l| rust_line_code(l).is_some_and(|code| code.ends_with(']')), first)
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
