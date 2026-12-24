// codechi:test zit
use super::inline_language::InlineLanguage;
use super::bound_names::bound_names;

#[test]
fn dispatches_by_language() {
    for (text, language, expected) in [
        ("let x = 1; let x = 2;", InlineLanguage::Rust, vec!["x"]),
        ("lambda x: x + y", InlineLanguage::Python, vec!["x"]),
    ] {
        assert_eq!(bound_names(text, language, false).unwrap(), expected, "{text}");
    }
}
