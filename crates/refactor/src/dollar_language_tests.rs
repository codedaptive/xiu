// codechi:test zut
use crate::dollar_language::dollar_language;

#[test]
fn dollar_language_rows() {
    for (language, expected) in [
        ("typescript", true),
        ("tsx", true),
        ("javascript", true),
        ("jsx", true),
        ("rust", false),
        ("python", false),
        ("swift", false),
        ("go", false),
        ("", false),
    ] {
        assert_eq!(dollar_language(language), expected, "{language:?}");
    }
}
