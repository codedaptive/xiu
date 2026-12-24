// codechi:test zit
use super::inline_language::InlineLanguage::{Python, Rust};
use super::captured_name::captured_name;
use super::{python_forms::python_forms, rust_forms::rust_forms};
use ting::InlineParam;

#[test]
fn captured_name_rows() {
    let params = [InlineParam { name: Some("p".into()), text: "p".into() }];
    for (label, language, body, arg, expected) in [
        ("closure capture", Rust, "xs.map(|i| i + p)", "i", Some("i")),
        ("closure safe", Rust, "xs.map(|i| i + p)", "k", None),
        ("outside closure", Rust, "xs.map(|i| i) + p", "i", None),
        ("match capture", Rust, "match o { Some(v) => v + p, None => 0 }", "v + 1", Some("v")),
        ("comprehension capture", Python, "[p * i for i in xs]", "i", Some("i")),
        ("first iterable", Python, "[i for i in p]", "i", None),
        ("inner parameter", Rust, "{ fn inner(n: i32) -> i32 { n } inner(p) }", "n", None),
        ("inner function", Rust, "{ fn inner(n: i32) -> i32 { n } inner(p) }", "inner", Some("inner")),
        ("walrus", Python, "(y := 1) + p", "y", Some("y")),
    ] {
        let forms = if language == Rust { rust_forms(body) } else { python_forms(body) }.unwrap();
        assert_eq!(captured_name(body, &params, &[arg.into()], &forms, language), Ok(expected.map(str::to_owned)), "{label}");
    }
}
