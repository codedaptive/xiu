// codechi:test zut
use crate::language::Language::{Python, Rust};
use super::body_error::BodyError;
use super::inline_body::InlineBody::{Statement, Value};
use super::read_inline_body::read_inline_body;

#[test]
fn read_inline_body_rows() {
    for (language, source, body, expected) in [
        (Rust, "fn f() { x + 1 }", "x + 1", Ok(Value("x + 1".into()))),
        (Rust, "fn f() { touch(x); }", "touch(x);", Ok(Statement("touch(x)".into()))),
        (Python, "def f(x): return x + 1", "x + 1", Ok(Value("x + 1".into()))),
        (Python, "def f(x): x + 1", "x + 1", Ok(Statement("x + 1".into()))),
        (Rust, "", "x", Err("a definition whose body cannot be read")),
        (Rust, "fn f() { let a = 1; }", "let a = 1;", Err("a declaration or control statement")),
        (Rust, "", "let a = 1;", Err("a definition whose body cannot be read")),
    ] {
        assert_eq!(
            read_inline_body(source, body, language),
            expected.map_err(|text| BodyError::Unreadable(text.into())),
            "{source:?} / {body:?}"
        );
    }
}
