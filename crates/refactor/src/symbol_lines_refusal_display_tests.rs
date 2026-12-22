// codechi:test zut
use crate::SymbolLinesRefusal::*;

#[test]
fn refusal_display_rows() {
    for (case, error, location, reason) in [
        ("range", OutsideFile { start_line: 3, end_line: 5, line_count: 2 }, "lines 3 to 5", "2 lines"),
        ("parted", PartedRun { line: 4 }, "line 4:", "parted"),
        ("tail", MultiLineAttribute { line: 5 }, "line 5:", "several lines"),
        ("block", BlockComment { line: 6 }, "line 6:", "block comment"),
        ("literal", Unreadable { line: 7 }, "line 7:", "literal"),
        ("annotation", Annotation { line: 8 }, "line 8:", "annotation"),
    ] {
        let message = error.to_string();
        assert!(message.starts_with(location) && message.contains(reason), "{case}: {message}");
    }
}
