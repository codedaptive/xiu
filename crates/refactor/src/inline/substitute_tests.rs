// codechi:test zit
use crate::language::Language::{Python, Rust};
use super::substitute::substitute;
use super::InlineParam;

#[test]
fn substitute_rows() {
    let params = [InlineParam { name: Some("v".into()), text: "v".into() }];
    for (label, language, body, arg, expected) in [
        ("literal and field", Python, "('v', v.v, v2)", "x", "('v', x.v, v2)"),
        ("macro not inequality", Rust, "v !(v) && v != 0", "x", "v !(x) && x != 0"),
        ("keyword", Python, "f(v=v)", "x", "f(v=x)"),
        ("range", Rust, "0..v", "x", "0..x"),
        ("integer range start", Rust, "v..10", "5", "5..10"),
        ("label", Rust, "P { v: v }", "x", "P { v: x }"),
        ("integer method", Python, "v.bit_length()", "5", "(5).bit_length()"),
        ("integer receiver", Rust, "v .pow(2)", "5", "(5) .pow(2)"),
    ] {
        assert_eq!(substitute(body, &params, &[arg.into()], language), Ok(expected.into()), "{label}");
    }
}
