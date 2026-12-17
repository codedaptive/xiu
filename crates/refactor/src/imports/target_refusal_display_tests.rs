// codechi:test zut
use super::TargetRefusal;

#[test]
fn target_refusal_display_rows() {
    let rows = [
        (
            TargetRefusal::UnsupportedLanguage { language: "go".into() },
            Some("not supported for go yet"),
            &[][..],
        ),
        (
            TargetRefusal::ModClash { line: 14, name: "receipt".into() },
            None,
            &["14", "receipt"][..],
        ),
        (
            TargetRefusal::CrateRoot,
            None,
            &["crate root", "nothing was changed"][..],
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
