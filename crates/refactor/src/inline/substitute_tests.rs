use super::language::Language::{Python, Rust};
use super::substitute::substitute;
use super::InlineParam;

#[test]
fn substitute_rows() {
    let params = [InlineParam { name: Some("v".into()), text: "v".into() }];
    for (label, language, body, expected) in [
        ("literal and field", Python, "('v', v.v, v2)", "('v', x.v, v2)"),
        ("macro not inequality", Rust, "v !(v) && v != 0", "v !(x) && x != 0"),
        ("keyword", Python, "f(v=v)", "f(v=x)"),
    ] {
        assert_eq!(substitute(body, &params, &["x".into()], language), Ok(expected.into()), "{label}");
    }
}
