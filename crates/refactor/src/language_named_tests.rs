// codechi:test zut
use crate::language::Language;

#[test]
fn language_named_rows() {
    for (name, expected) in [
        ("rust", Some(Language::Rust)),
        ("python", Some(Language::Python)),
        ("swift", Some(Language::Swift)),
        ("typescript", Some(Language::TypeScript)),
        ("tsx", Some(Language::TypeScript)),
        ("go", Some(Language::Go)),
        ("Rust", None),
        ("ts", None),
        ("javascript", None),
        ("", None),
    ] {
        assert_eq!(Language::named(name), expected, "{name:?}");
    }
}
