// codechi:test zut
use crate::language::Language::{Python, Rust};
use super::closes_unopened;

#[test]
fn closes_unopened_rows() {
    for (case, code, lang, want) in [
        ("bare", ")", Some(Python), Some(true)),
        ("call", "foo(a)", Some(Python), Some(false)),
        ("extra", "a]]", Some(Rust), Some(true)),
        ("quoted", "\"]\"", Some(Rust), Some(false)),
        ("quoted opener", "'(')", Some(Python), Some(true)),
        ("raw opener", "'(')", None, Some(false)),
        ("brace", "}", Some(Rust), Some(false)),
        ("literal", "\"open)", Some(Rust), None),
        ("string tail", "two\";", Some(Rust), Some(false)),
        ("mismatch", "(]", None, Some(true)),
    ] {
        assert_eq!(closes_unopened(code, lang), want, "{case}");
    }
}
