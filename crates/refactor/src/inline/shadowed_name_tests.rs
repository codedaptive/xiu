// codechi:test zit
use super::language::Language::{Python, Rust};
use super::shadowed_name::shadowed_name;
use super::InlineParam;

#[test]
fn shadowed_name_rows() {
    for (language, body, param, binding, expected) in [
        (Rust, "a + STEP", "a", "STEP", Some("STEP")),
        (Rust, "a + STEP", "a", "a", None),
        (Python, "[i * x for i in range(3)]", "x", "i", None),
        (Rust, "vec![a]", "a", "vec", Some("vec")),
        (Rust, "drop(a)", "a", "drop", Some("drop")),
        (Python, "len(a)", "a", "*", Some("len")),
        (Rust, "STEP != a", "a", "STEP", Some("STEP")),
    ] {
        let params = [InlineParam { name: Some(param.into()), text: param.into() }];
        let result = shadowed_name(body, &params, &[binding.into()], language);
        assert_eq!(result, Ok(expected.map(str::to_owned)), "{body} with {binding}");
    }
}
