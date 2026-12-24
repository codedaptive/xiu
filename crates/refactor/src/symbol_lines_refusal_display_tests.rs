// codechi:test zut
use crate::SymbolLinesRefusal::*;

#[test]
fn refusal_display_rows() {
    for (case, error, expected) in [
        ("range", OutsideFile { start_line: 3, end_line: 5, line_count: 2 }, "lines 3 to 5 are outside the file of 2 lines"),
        ("parted", PartedRun { line: 4 }, "line 4: an attribute, decorator or doc line parted from the symbol"),
        ("tail", MultiLineAttribute { line: 5 }, "line 5: the last line of an attribute or decorator over several lines"),
        ("block", BlockComment { line: 6 }, "line 6: a block comment over several lines or a doc block, which may hide an attribute"),
        ("literal", Unreadable { line: 7 }, "line 7: a literal that does not close on the line"),
        ("annotation", Annotation { line: 8 }, "line 8: an annotation or attribute Xiu does not read yet"),
        ("other code", OtherCode { line: 9 }, "line 9: other code shares the symbol's line"),
    ] {
        assert_eq!(error.to_string(), expected, "{case}");
    }
}
