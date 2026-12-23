// codechi:test zut
use crate::{CutSymbolRefusal, RemoveRefusal, SymbolLinesRefusal};

#[test]
fn cut_symbol_refusal_placed_rows() {
    let rows = [
        (
            "lines with a line",
            CutSymbolRefusal::Lines(SymbolLinesRefusal::PartedRun { line: 1 }),
            "src/a.rs:1: an attribute, decorator or doc line parted from the symbol",
        ),
        (
            "lines outside",
            CutSymbolRefusal::Lines(SymbolLinesRefusal::OutsideFile {
                start_line: 1, end_line: 2, line_count: 1,
            }),
            "src/a.rs: lines 1 to 2 are outside the file of 1 lines",
        ),
        (
            "remove",
            CutSymbolRefusal::Remove(RemoveRefusal::NameNotInRange {
                name: "zz".into(), start_line: 2, end_line: 2,
            }),
            "src/a.rs: `zz` is not on lines 2 to 2",
        ),
    ];
    for (case, refusal, expected) in rows {
        assert_eq!(refusal.placed("src/a.rs"), expected, "{case}");
    }
}
