// codechi:test zut
use crate::SymbolLinesRefusal::*;

#[test]
fn refusal_reason_rows() {
    for (error, expected) in [
        (
            OutsideFile { start_line: 3, end_line: 5, line_count: 2 },
            "lines 3 to 5 are outside the file of 2 lines",
        ),
        (PartedRun { line: 4 }, "an attribute, decorator or doc line parted from the symbol"),
        (MultiLineAttribute { line: 5 }, "the last line of an attribute or decorator over several lines"),
        (
            BlockComment { line: 6 },
            "a block comment over several lines or a doc block, which may hide an attribute",
        ),
        (Unreadable { line: 7 }, "a literal that does not close on the line"),
        (Annotation { line: 8 }, "an annotation or attribute Xiu does not read yet"),
        (OtherCode { line: 9 }, "other code shares the symbol's line"),
    ] {
        assert_eq!(error.reason(), expected, "{error:?}");
    }
}
