// codechi:test zut
use super::apply_line_edits;
use crate::ImportEdit::{Delete, InsertAfter, Replace};

#[test]
fn edits_use_original_line_numbers() {
    let add = |line, s: &str| InsertAfter { line, text: s.into() };
    let replace = Replace { line: 2, text: "two".into() };
    for (old, edits, ending, expected) in [
        ("one\r\n2\nthree", vec![add(0, "zero"), replace.clone(), add(2, "more")], "\r\n",
            Some("zero\r\none\r\ntwo\r\nmore\r\nthree")),
        ("a\nb\nc", vec![Delete { line: 2 }, add(2, "x"), add(2, "y")], "\n", Some("a\nx\ny\nc")),
        ("a\r\nb\nc", vec![add(3, ""), add(3, "d")], "\r\n", Some("a\r\nb\nc\r\n\r\nd\r\n")),
        ("a\nb", vec![replace, Delete { line: 2 }], "\n", None),
        ("a", vec![Delete { line: 1 }, Delete { line: 1 }], "\n", None),
        ("", vec![add(0, "x"), add(0, "y")], "\n", Some("x\ny\n")),
    ] {
        assert_eq!(apply_line_edits(old, edits, ending).ok().as_deref(), expected, "{old:?}");
    }
}
