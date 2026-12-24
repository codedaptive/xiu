// codechi:test zit
use super::inline_language::InlineLanguage::{Python, Rust};
use super::{body_forms::body_forms, bound_at::bound_at};

#[test]
fn body_forms_rows() {
    for (label, language, text, name, offset, expected) in [
        ("rust closure", Rust, "|x| x", "x", 4, Ok(true)),
        ("python lambda", Python, "lambda x: x", "x", 10, Ok(true)),
        ("python pipe", Python, "|x| x", "x", 4, Ok(false)),
        ("unreadable pattern", Rust, "match c { Red => 1, _ => 0 }", "c", 6, Err("a pattern name refactor cannot read")),
    ] {
        let result = body_forms(text, language).map(|forms| bound_at(&forms, name, offset));
        assert_eq!(result, expected.map_err(str::to_owned), "{label}");
    }
}
