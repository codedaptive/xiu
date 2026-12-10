// The outer attribute lines directly above a Rust use.

use super::ImportRefusal;
use super::rust_line_code::rust_line_code;

/// The 1-based numbers, in ascending order, of the run of outer attribute lines directly above line `line` of
/// `file_lines` (every line of the file, in order). Each line is judged by its code, as rust_line_code answers: its
/// comments left out, so a comment after an attribute's `]`, or a comment ending in `]`, changes nothing. An outer
/// attribute line is one whose code starts with `#[` and ends with `]`; the run stops at the first other line. A line
/// in the run's place whose code ends with `]` but does not start with `#[` (or `#![`) is the tail of an attribute
/// over several lines, whose start is not read: refused as "an attribute over several lines" at `line`. Past the
/// run, lines whose code is empty (blank and comment lines) are a gap Rust attaches an outer attribute across, so
/// the first line past the gap decides: an outer attribute, or the tail of one, belongs to the use too but is not
/// directly above it, refused as "an attribute separated from its use"; a line rust_line_code cannot judge alone
/// (it opens or closes a block comment over several lines, which may hide an attribute) is refused as "a block
/// comment over several lines above a use". An inner attribute (`#![...]`) belongs to the enclosing module, not to
/// the use, and ends the walk like any other code.
pub(crate) fn attribute_lines_above(line: usize, file_lines: &[&str]) -> Result<Vec<usize>, ImportRefusal> {
    let refuse = |form| Err(ImportRefusal::UnsafeForm { line, form });
    let mut codes = (1..line.min(file_lines.len() + 1)).rev().map(|at| (at, rust_line_code(file_lines[at - 1])));
    let mut above = Vec::new();
    let mut past_run = None;
    for (at, code) in codes.by_ref() {
        match code {
            Some(code) if code.starts_with("#[") && code.ends_with(']') => above.push(at),
            Some(code) if attribute_tail(&code) => return refuse("an attribute over several lines"),
            code => {
                past_run = Some(code);
                break;
            }
        }
    }
    let past_gap = past_run.into_iter().chain(codes.map(|(_, code)| code)).find(|code| code.as_deref() != Some(""));
    match past_gap {
        Some(None) => refuse("a block comment over several lines above a use"),
        Some(Some(code)) if code.starts_with("#[") || attribute_tail(&code) => {
            refuse("an attribute separated from its use")
        }
        _ => {
            above.reverse();
            Ok(above)
        }
    }
}

// Whether `code`, not itself a whole outer attribute, ends an attribute begun on a line above it.
fn attribute_tail(code: &str) -> bool {
    code.ends_with(']') && !code.starts_with("#[") && !code.starts_with("#![")
}
