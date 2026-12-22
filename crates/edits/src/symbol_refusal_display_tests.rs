// codechi:test zut
use crate::SymbolRefusal;

#[test]
fn symbol_refusal_displays_its_cause() {
    let rows: [(SymbolRefusal, &[&str]); 3] = [
        (SymbolRefusal::OldSourceNotFound, &["old_source", "does not match"]),
        (SymbolRefusal::SpanOutsideText, &["outside the file's text", "changed"]),
        (SymbolRefusal::SpanMismatch, &["does not start on the line", "character boundaries", "changed"]),
    ];
    for (refusal, tokens) in rows {
        let text = refusal.to_string();
        for token in tokens {
            assert!(text.contains(token), "{text:?} lacks {token:?}");
        }
    }
}
