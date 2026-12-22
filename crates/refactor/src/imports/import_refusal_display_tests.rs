// codechi:test zut
// tests for import_refusal_display.rs

use crate::ImportRefusal;

#[test]
fn import_refusal_display_rows() {
    // Each row: the refusal, then its exact text.
    let rows: [(ImportRefusal, &str); 3] = [
        (
            ImportRefusal::UnsupportedLanguage {
                language: "go".to_string(),
            },
            "not supported for go yet",
        ),
        (
            ImportRefusal::UnsafeForm {
                line: 14,
                form: "a glob import",
            },
            "line 14: a glob import cannot be rewritten safely; nothing was changed",
        ),
        (
            ImportRefusal::UnsafeMove {
                form: "a __future__ import",
            },
            "a __future__ import cannot be rewritten safely; nothing was changed",
        ),
    ];
    for (refusal, exact) in rows {
        assert_eq!(refusal.to_string(), exact, "{refusal:?}");
    }
}
