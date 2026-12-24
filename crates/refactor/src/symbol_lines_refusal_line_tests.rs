// codechi:test zut
use crate::SymbolLinesRefusal::*;

#[test]
fn refusal_line_rows() {
    for (error, expected) in [
        (OutsideFile { start_line: 3, end_line: 5, line_count: 2 }, None),
        (PartedRun { line: 4 }, Some(4)),
        (MultiLineAttribute { line: 5 }, Some(5)),
        (BlockComment { line: 6 }, Some(6)),
        (Unreadable { line: 7 }, Some(7)),
        (Annotation { line: 8 }, Some(8)),
        (OtherCode { line: 9 }, Some(9)),
    ] {
        assert_eq!(error.line(), expected, "{error:?}");
    }
}
