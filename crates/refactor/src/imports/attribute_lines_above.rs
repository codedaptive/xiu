// The outer attribute lines directly above a Rust use.

use super::ImportRefusal;

/// The 1-based numbers, in ascending order, of the run of outer attribute lines directly above line `line` of
/// `file_lines` (every line of the file, in order; a trailing '\r' is ignored): lines whose trimmed text starts with
/// `#[` and ends with `]`. The run stops at the first other line. A line in the run's place that ends with `]` but is
/// not a whole outer attribute is the tail of an attribute over several lines, whose start is not read: refused as
/// "an attribute over several lines" at `line`. An inner attribute (`#![...]`) and a `//` comment end the run without
/// a refusal: neither belongs to the use.
pub(crate) fn attribute_lines_above(line: usize, file_lines: &[&str]) -> Result<Vec<usize>, ImportRefusal> {
    let mut above = Vec::new();
    for at in (1..line.min(file_lines.len() + 1)).rev() {
        let text = file_lines[at - 1].trim();
        if text.starts_with("#[") && text.ends_with(']') {
            above.push(at);
        } else if text.ends_with(']') && !text.starts_with("#![") && !text.starts_with("//") {
            return Err(ImportRefusal::UnsafeForm {
                line,
                form: "an attribute over several lines",
            });
        } else {
            break;
        }
    }
    above.reverse();
    Ok(above)
}
