// codechi:test zit

use super::attribute_lines_above::attribute_lines_above;
use crate::ImportRefusal;

// One row: name, the use's line, the file's lines, the expected attribute lines or refusal.
type Row = (&'static str, usize, &'static [&'static str], Result<Vec<usize>, ImportRefusal>);

const USE: &str = "use a::b;";

#[test]
fn attribute_lines_above_rows() {
    let separated = |line| Err(ImportRefusal::UnsafeForm { line, form: "an attribute separated from its use" });
    let rows: [Row; 28] = [
        ("a bracketed line that opens its own bracket", 2, &["[a, b]", USE], Ok(vec![])),
        (
            "the opening line of an attribute over several lines",
            2,
            &["#[cfg(any(", USE],
            Err(ImportRefusal::UnsafeForm { line: 2, form: "an attribute over several lines" }),
        ),
        ("two whole attributes", 2, &[r#"#[doc = "]"] #[cfg(test)]"#, USE], Ok(vec![1])),
        ("attributed code ending in a bracket", 2, &["#[a] let x = [1]", USE], Ok(vec![])),
        ("none", 2, &["use a::c;", USE], Ok(vec![])),
        ("an attribute with a trailing comment", 2, &["#[cfg(test)] // note", USE], Ok(vec![1])),
        ("an attribute with a trailing block comment", 2, &["#[cfg(test)] /* note */", USE], Ok(vec![1])),
        ("code whose comment ends in ']'", 2, &["use a::c; // see [docs]", USE], Ok(vec![])),
        (
            "an attribute above a block comment over several lines",
            4,
            &["#[cfg(test)]", "/* a", "   b */", USE],
            Err(ImportRefusal::UnsafeForm { line: 4, form: "a block comment over several lines above a use" }),
        ),
        ("first line", 1, &[USE], Ok(vec![])),
        ("a run of two, ascending", 4, &["", "#[cfg(test)]\r", "  #[allow(unused)]", USE], Ok(vec![2, 3])),
        ("an attribute above a blank line", 3, &["#[cfg(test)]", "", USE], separated(3)),
        ("an attribute above a comment and a blank line", 4, &["#[cfg(test)]", "// note", "", USE], separated(4)),
        ("a run, a gap, then another attribute", 4, &["#[a]", "", "#[b]", USE], separated(4)),
        ("open attribute past a gap", 3, &["#[cfg(any(", "", USE], separated(3)),
        ("whole and open attributes past a gap", 3, &["#[a] #[b(", "", USE], separated(3)),
        ("indexing past a gap", 3, &["v[0]", "", USE], Ok(vec![])),
        ("bracketed line past a gap", 3, &["[a, b]", "", USE], Ok(vec![])),
        (
            "attribute with an extra closing bracket",
            2,
            &["#[a]]", USE],
            Err(ImportRefusal::UnsafeForm { line: 2, form: "a stray closing bracket" }),
        ),
        (
            "two whole attributes with an extra closing bracket",
            2,
            &["#[a] #[b]]", USE],
            Err(ImportRefusal::UnsafeForm { line: 2, form: "a stray closing bracket" }),
        ),
        ("indexing directly above", 2, &["let a = v[0]", USE], Ok(vec![])),
        ("code above a blank line", 3, &["use a::c;", "", USE], Ok(vec![])),
        ("an inner attribute ends the run", 3, &["#![deny(x)]", "#[cfg(test)]", USE], Ok(vec![2])),
        (
            "the tail of an attribute over several lines",
            3,
            &["#[cfg(any(", "    test))]", USE],
            Err(ImportRefusal::UnsafeForm { line: 3, form: "an attribute over several lines" }),
        ),
        ("an attribute on a use directly above", 2, &["#[cfg(test)] use a::c;", USE], Ok(vec![])),
        ("an attribute on a use past a gap", 3, &["#[cfg(test)] use a::c;", "", USE], Ok(vec![])),
        ("an attributed item past a gap", 3, &["#[test] fn t() {}", "", USE], Ok(vec![])),
        ("nested block on one line", 2, &["/* a /* b */ c */", USE], Ok(vec![])),
    ];
    let failures: Vec<String> = (rows.into_iter())
        .filter_map(|(name, line, file, expected)| {
            let answer = attribute_lines_above(line, file);
            (answer != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
