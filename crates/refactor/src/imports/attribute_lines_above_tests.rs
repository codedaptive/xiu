// Tests for attribute_lines_above.

use super::attribute_lines_above::attribute_lines_above;
use crate::ImportRefusal;

// One row: name, the use's line, the file's lines, the expected attribute lines or refusal.
type Row = (&'static str, usize, &'static [&'static str], Result<Vec<usize>, ImportRefusal>);

const USE: &str = "use a::b;";

#[test]
fn attribute_lines_above_rows() {
    let separated = |line| Err(ImportRefusal::UnsafeForm { line, form: "an attribute separated from its use" });
    let rows: [Row; 10] = [
        ("none", 2, &["use a::c;", USE], Ok(vec![])),
        ("an attribute with a trailing comment", 2, &["#[cfg(test)] // note", USE], Ok(vec![1])),
        ("first line", 1, &[USE], Ok(vec![])),
        ("a run of two, ascending", 4, &["", "#[cfg(test)]\r", "  #[allow(unused)]", USE], Ok(vec![2, 3])),
        ("an attribute above a blank line", 3, &["#[cfg(test)]", "", USE], separated(3)),
        ("an attribute above a comment and a blank line", 4, &["#[cfg(test)]", "// note", "", USE], separated(4)),
        ("a run, a gap, then another attribute", 4, &["#[a]", "", "#[b]", USE], separated(4)),
        ("code above a blank line", 3, &["use a::c;", "", USE], Ok(vec![])),
        ("an inner attribute ends the run", 3, &["#![deny(x)]", "#[cfg(test)]", USE], Ok(vec![2])),
        (
            "the tail of an attribute over several lines",
            3,
            &["#[cfg(any(", "    test))]", USE],
            Err(ImportRefusal::UnsafeForm { line: 3, form: "an attribute over several lines" }),
        ),
    ];
    for (name, line, file, expected) in rows {
        assert_eq!(attribute_lines_above(line, file), expected, "{name}");
    }
}
