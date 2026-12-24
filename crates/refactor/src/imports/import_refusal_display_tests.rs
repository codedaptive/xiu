// codechi:test zut
// tests for import_refusal_display.rs

use crate::ImportRefusal;

#[test]
fn import_refusal_display_rows() {
    let rows: [(ImportRefusal, &str); 4] = [
        (
            ImportRefusal::UnsupportedLanguage {
                language: "go".to_string(),
            },
            "not supported for go yet",
        ),
        (
            ImportRefusal::UnsupportedLanguage {
                language: "typescript".to_string(),
            },
            "not supported for typescript yet",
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
