// codechi:test zut
use super::identifier_len::identifier_len;
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};

#[test]
fn identifier_len_rows() {
    for (language, text, leading, trailing) in [
        (TypeScript, "$é_2.#$x", 5, 2),
        (Swift, "$é_2.#$x", 0, 1),
        (Go, "box.水", 3, 3),
        (Rust, "r#if", 1, 2),
        (Python, "42_value ", 8, 0),
    ] {
        assert_eq!(identifier_len(text.as_bytes(), language), leading, "{language:?} {text}");
        assert_eq!(identifier_len(text.as_bytes().iter().rev(), language), trailing, "{language:?} {text}");
    }
}
