// codechi:test zut
use super::lines_refusal;
use refactor::SymbolLinesRefusal::*;

#[test]
fn refusals_name_the_file_and_offending_line() {
    for (path, refusal, expected) in [
        ("a.rs", OutsideFile { start_line: 3, end_line: 4, line_count: 2 },
            "a.rs: lines 3 to 4 are outside the file of 2 lines"),
        ("a.rs", PartedRun { line: 1 },
            "a.rs:1: an attribute, decorator or doc line parted from the symbol"),
        ("a.py", MultiLineAttribute { line: 12 },
            "a.py:12: the last line of an attribute or decorator over several lines"),
        ("b.rs", BlockComment { line: 4 },
            "b.rs:4: a block comment over several lines or a doc block, which may hide an attribute"),
        ("b.py", Unreadable { line: 5 }, "b.py:5: a literal that does not close on the line"),
        ("a.ts", Annotation { line: 6 }, "a.ts:6: an annotation or attribute Xiu does not read yet"),
    ] {
        assert_eq!(lines_refusal(path, &refusal), expected, "{refusal:?}");
    }
}
