// codechi:test zit
use super::inline_language::InlineLanguage::{Python, Rust};
use super::shadowed_name::shadowed_name;
use super::{python_forms::python_forms, rust_forms::rust_forms};
use ting::InlineParam;

#[test]
fn shadowed_name_rows() {
    for (language, body, param, binding, expected) in [
        (Rust, "xs.map(|i| i + a)", "a", "i", None),
        (Rust, "xs.map(|i| i) + i", "a", "i", Some("i")),
        (Python, "[i for i in a] + [i]", "a", "i", Some("i")),
        (Rust, "if let Some(v) = a { v } else { v }", "a", "v", Some("v")),
        (Rust, "a + STEP", "a", "STEP", Some("STEP")),
        (Rust, "a + STEP", "a", "a", None),
        (Python, "[i * x for i in range(3)]", "x", "i", None),
        (Rust, "vec![a]", "a", "vec", Some("vec")),
        (Rust, "drop(a)", "a", "drop", Some("drop")),
        (Python, "len(a)", "a", "*", Some("len")),
        (Rust, "STEP != a", "a", "STEP", Some("STEP")),
    ] {
        let params = [InlineParam { name: Some(param.into()), text: param.into() }];
        let forms = if language == Rust { rust_forms(body) } else { python_forms(body) }.unwrap();
        let result = shadowed_name(body, &params, &forms, &[binding.into()], language);
        assert_eq!(result, Ok(expected.map(str::to_owned)), "{body} with {binding}");
    }
}
