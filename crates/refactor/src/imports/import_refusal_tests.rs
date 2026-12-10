// tests for import_refusal.rs

use crate::ImportRefusal;

#[test]
fn import_refusal_display_rows() {
    // Each row: the refusal, then either its exact text or the tokens its text must contain.
    let rows: [(ImportRefusal, Option<&str>, &[&str]); 3] = [
        (
            ImportRefusal::UnsupportedLanguage {
                language: "go".to_string(),
            },
            Some("not supported for go yet"),
            &[],
        ),
        (
            ImportRefusal::UnsafeForm {
                line: 14,
                form: "a glob import",
            },
            None,
            &["14", "a glob import"],
        ),
        (
            ImportRefusal::UnsafeMove {
                form: "a __future__ import",
            },
            Some("a __future__ import cannot be rewritten safely; nothing was changed"),
            &[],
        ),
    ];
    for (refusal, exact, tokens) in rows {
        let text = refusal.to_string();
        if let Some(exact) = exact {
            assert_eq!(text, exact, "{refusal:?}");
        }
        for token in tokens {
            assert!(text.contains(token), "{refusal:?}: {text:?} lacks {token:?}");
        }
    }
}
