// The outer attribute lines directly above a Rust use.

use super::ImportRefusal;

/// The 1-based numbers, in ascending order, of the run of outer attribute lines directly above line `line` of
/// `file_lines` (every line of the file, in order; a trailing '\r' is ignored): lines whose trimmed text starts with
/// `#[` and ends with `]`, a trailing `//` comment after that `]` aside. The run stops at the first other line. A line
/// in the run's place that ends with `]` but is not a whole outer attribute is the tail of an attribute over several
/// lines, whose start is not read: refused as "an attribute over several lines" at `line`. Rust attaches an outer
/// attribute to the next item across blank and comment lines, so when the first line above the run, past blank, `//`
/// and whole-line `/* ... */` lines, is an outer attribute (or the tail of one), it belongs to the use too but is not
/// directly above it: refused as "an attribute separated from its use" at `line`. An inner attribute (`#![...]`)
/// belongs to the enclosing module, not to the use.
pub(crate) fn attribute_lines_above(line: usize, file_lines: &[&str]) -> Result<Vec<usize>, ImportRefusal> {
    let refuse = |form| Err(ImportRefusal::UnsafeForm { line, form });
    let mut lines = (1..line.min(file_lines.len() + 1)).rev().map(|at| (at, file_lines[at - 1].trim()));
    let mut above = Vec::new();
    let mut gap_start = None;
    for (at, text) in lines.by_ref() {
        match outer_attribute(text) {
            Some(true) => above.push(at),
            Some(false) => return refuse("an attribute over several lines"),
            None => {
                gap_start = Some(text);
                break;
            }
        }
    }
    let past_gap = (gap_start.into_iter().chain(lines.map(|(_, text)| text))).find(|text| !comment_or_blank(text));
    if past_gap.is_some_and(|text| outer_attribute(text).is_some()) {
        return refuse("an attribute separated from its use");
    }
    above.reverse();
    Ok(above)
}

// A blank line, a `//` line, or a line that is entirely one `/* ... */` comment.
fn comment_or_blank(text: &str) -> bool {
    let block = text.strip_prefix("/*").and_then(|rest| rest.find("*/")).map(|at| at + 4 == text.len());
    only_comment(text) || block == Some(true)
}

// Whether `rest` is only whitespace, or whitespace then a `//` comment.
fn only_comment(rest: &str) -> bool {
    let rest = rest.trim_start();
    rest.is_empty() || rest.starts_with("//")
}

// Some(true) for a whole outer attribute line, Some(false) for a line ending an attribute begun above it, None for
// any other line. Each is judged by its code: the text up to its last `]` when only whitespace and a `//` comment
// follow it. The last `]`, not the first `//`, since a `//` can sit inside an attribute's string (`"http://x"`).
fn outer_attribute(text: &str) -> Option<bool> {
    let code = text.rfind(']').filter(|&at| only_comment(&text[at + 1..])).map_or(text, |at| &text[..=at]);
    if code.starts_with("#[") && code.ends_with(']') {
        Some(true)
    } else if code.ends_with(']') && !code.starts_with("#![") && !code.starts_with("//") {
        Some(false)
    } else {
        None
    }
}
