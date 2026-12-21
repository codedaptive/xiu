// codechi:test zut
use crate::language::Language::{Python, Rust};
use super::free_identifier_strings::free_identifier_strings;

#[test]
fn free_identifier_strings_rows() {
    for (language, text, expected) in [
        (Rust, "x + x", Ok(vec!["x".into(), "x".into()])),
        (Rust, "m::item(x)", Ok(vec!["m".into(), "x".into()])),
        (Rust, "P { v }", Err("a struct field shorthand".into())),
        (Python, "é + 水", Ok(vec!["é".into(), "水".into()])),
        (Python, "a + b # c", Err("a comment".into())),
    ] {
        assert_eq!(free_identifier_strings(text, language), expected, "{text}");
    }
}
