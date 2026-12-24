// codechi:test zut
use crate::SymbolLinesRefusal;

#[test]
fn symbol_lines_refusal_placed_rows() {
    let rows = [
        (
            "PartedRun", SymbolLinesRefusal::PartedRun { line: 4 },
            "a.rs:4: an attribute, decorator or doc line parted from the symbol",
        ),
        (
            "Annotation", SymbolLinesRefusal::Annotation { line: 8 },
            "a.rs:8: an annotation or attribute Xiu does not read yet",
        ),
        (
            "OtherCode", SymbolLinesRefusal::OtherCode { line: 9 },
            "a.rs:9: other code shares the symbol's line",
        ),
        (
            "OutsideFile", SymbolLinesRefusal::OutsideFile { start_line: 3, end_line: 5, line_count: 2 },
            "a.rs: lines 3 to 5 are outside the file of 2 lines",
        ),
    ];
    for (case, refusal, expected) in rows {
        assert_eq!(refusal.placed("a.rs"), expected, "{case}");
    }
}
