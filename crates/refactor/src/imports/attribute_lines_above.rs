// The outer attribute lines directly above a Rust use.

use super::ImportRefusal;

/// The 1-based numbers, in ascending order, of the run of outer attribute lines directly above line `line` of
/// `file_lines` (every line of the file, in order; a trailing '\r' is ignored): lines whose trimmed text starts with
/// `#[` and ends with `]`. The run stops at the first other line. A line in the run's place that ends with `]` but is
/// not a whole outer attribute is the tail of an attribute over several lines, whose start is not read: refused as
/// "an attribute over several lines" at `line`. Rust attaches an outer attribute to the next item across blank and
/// `//` lines, so when the first line above the run, past blank and `//` lines, is an outer attribute (or the tail of
/// one), it belongs to the use too but is not directly above it: refused as "an attribute separated from its use" at
/// `line`. An inner attribute (`#![...]`) belongs to the enclosing module, not to the use.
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
    let past_gap = (gap_start.into_iter().chain(lines.map(|(_, text)| text)))
        .find(|text| !(text.is_empty() || text.starts_with("//")));
    if past_gap.is_some_and(|text| outer_attribute(text).is_some()) {
        return refuse("an attribute separated from its use");
    }
    above.reverse();
    Ok(above)
}

// Some(true) for a whole outer attribute line, Some(false) for a line ending an attribute begun above it, None for
// any other line.
fn outer_attribute(text: &str) -> Option<bool> {
    if text.starts_with("#[") && text.ends_with(']') {
        Some(true)
    } else if text.ends_with(']') && !text.starts_with("#![") && !text.starts_with("//") {
        Some(false)
    } else {
        None
    }
}
