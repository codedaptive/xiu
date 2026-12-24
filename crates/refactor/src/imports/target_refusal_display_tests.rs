// codechi:test zut
use super::TargetRefusal;

#[test]
fn target_refusal_display_rows() {
    let rows = [
        (
            TargetRefusal::UnsupportedLanguage { language: "go".into() },
            "not supported for go yet",
        ),
        (
            TargetRefusal::UnsupportedLanguage { language: "typescript".into() },
            "not supported for typescript yet",
        ),
        (
            TargetRefusal::ModClash { line: 14, name: "receipt".into() },
            "line 14: the parent module already declares mod receipt; nothing was changed",
        ),
        (
            TargetRefusal::CrateRoot,
            "the target is a crate root, which has no parent module to declare it in; nothing was changed",
        ),
    ];
    for (refusal, exact) in rows {
        assert_eq!(refusal.to_string(), exact, "{refusal:?}");
    }
}
