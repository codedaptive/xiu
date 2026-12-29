// codechi:test zut
use super::body_operator::body_operator;
use super::inline_language::InlineLanguage::{Go, Rust, Swift, TypeScript};

#[test]
fn body_operator_rows() {
    let several = Err("more than one statement");
    for (language, text, previous, expected) in [
        (Go, "\ny", "x", several),
        (Go, "\ny", "+", Ok(1)),
        (Swift, "\r\n.map(f)", "x", Ok(1)),
        (TypeScript, "\nfoo()", "!", several),
        (TypeScript, ";y", "x", several),
        (TypeScript, "=== b", "a", Ok(3)),
        (Swift, "!== b", "a", Ok(3)),
        (Go, "++", "x", Err("an assignment")),
        (TypeScript, "--", "x", Err("an assignment")),
        (Rust, "--x", "", Ok(1)),
    ] {
        assert_eq!(
            body_operator(text, previous, language, 0, &mut None),
            expected.map_err(String::from),
            "{language:?} {previous:?} {text:?}"
        );
    }
}
