// codechi:test zut
use super::inline_language::InlineLanguage;
use crate::language::Language;

#[test]
fn inline_language_converts_to_shared_language() {
    for (inline, expected) in [
        (InlineLanguage::Rust, Language::Rust),
        (InlineLanguage::Python, Language::Python),
    ] {
        assert_eq!(Language::from(inline), expected, "{inline:?}");
    }
}
