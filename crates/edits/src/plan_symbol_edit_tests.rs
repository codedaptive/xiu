// codechi:test zit
use crate::{plan_symbol_edit, LinesChanged, StringEditPlan, SymbolRefusal};

#[test]
fn plan_symbol_edit_plans_or_refuses_per_contract() {
    let planned = |new_text: &str, first: usize, last: usize| -> Result<StringEditPlan, SymbolRefusal> {
        Ok(StringEditPlan { new_text: new_text.to_string(), lines_changed: LinesChanged(Some((first, last))) })
    };
    let crlf = "a\r\nfn b() {\r\n}\r\nc\r\n";
    let lf = "a\nfn b() {\n}\nc\n";
    let rows = [
        ("a\nb\nc\n", 2, 2, 3, "b", "B", planned("a\nB\nc\n", 2, 2)),
        ("a\r\nb\r\nc\r\n", 2, 3, 4, "b", "B", planned("a\r\nB\r\nc\r\n", 2, 2)),
        (crlf, 2, 3, 14, "fn b() {\n}", "x", Err(SymbolRefusal::OldSourceNotFound)),
        ("abc", 1, 0, 4, "abc", "x", Err(SymbolRefusal::SpanOutsideText)),
        ("abc", 1, 2, 1, "", "x", Err(SymbolRefusal::SpanOutsideText)),
        ("a\nb\n", 1, 2, 3, "b", "x", Err(SymbolRefusal::SpanMismatch)),
        ("abc", 0, 0, 1, "a", "x", Err(SymbolRefusal::SpanMismatch)),
        ("é\n", 1, 1, 2, "", "x", Err(SymbolRefusal::SpanMismatch)),
        ("a\nb\nc\n", 2, 2, 4, "b\n", "", planned("a\nc\n", 2, 2)),
        // The same edit over CRLF and LF text names the same lines, (2, 4).
        (crlf, 2, 3, 14, "fn b() {\r\n}", "fn b() {\r\n    1\r\n}", planned("a\r\nfn b() {\r\n    1\r\n}\r\nc\r\n", 2, 4)),
        (lf, 2, 2, 12, "fn b() {\n}", "fn b() {\n    1\n}", planned("a\nfn b() {\n    1\n}\nc\n", 2, 4)),
    ];
    for (text, start_line, start_byte, end_byte, old, new, want) in rows {
        assert_eq!(
            plan_symbol_edit(text, start_line, start_byte, end_byte, old, new),
            want,
            "{text:?} {start_line} {start_byte}..{end_byte} {old:?} {new:?}"
        );
    }
}
