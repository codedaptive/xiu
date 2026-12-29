// codechi:test zut
use super::inline_language::InlineLanguage;
use crate::language::Language;

#[test]
fn inline_language_converts_to_shared_language() {
    for (inline, expected) in [
        (InlineLanguage::Rust, Language::Rust),
        (InlineLanguage::Python, Language::Python),
        (InlineLanguage::Go, Language::Go),
        (InlineLanguage::Swift, Language::Swift),
        (InlineLanguage::TypeScript, Language::TypeScript),
    ] {
        assert_eq!(Language::from(inline), expected, "{inline:?}");
    }
}
