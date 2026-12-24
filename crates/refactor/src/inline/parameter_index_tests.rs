// codechi:test zut
use super::form::Form;
use super::parameter_index::parameter_index;
use super::inline_language::InlineLanguage::{Python, Rust};
use ting::InlineParam;

#[test]
fn parameter_index_rows() {
    let params = [
        InlineParam { name: None, text: "(a, b)".into() },
        InlineParam { name: Some("x".into()), text: "x".into() },
        InlineParam { name: Some("y".into()), text: "y".into() },
    ];
    let forms = [Form { names: vec!["x".into()], scopes: vec![1..6; 1], call_site: false }];
    for (label, body, span, language, expected) in [
        ("Named parameter keeps its position", "x + y", 4..5, Rust, Some(2)),
        ("Unknown name has no index", "z", 0..1, Rust, None),
        ("Macro name is not a parameter use", "x !()", 0..1, Rust, None),
        ("Inequality keeps the parameter", "x != y", 0..1, Rust, Some(1)),
        ("Python bang keeps the parameter", "x!r", 0..1, Python, Some(1)),
        ("Local binding hides the parameter", "(|x| x, x)", 5..6, Rust, None),
        ("Parameter returns outside the binding", "(|x| x, x)", 8..9, Rust, Some(1)),
        ("Unnamed parameter cannot match its text", "(a, b)", 0..6, Rust, None),
    ] {
        assert_eq!(parameter_index(body, &span, &params, &forms, language), expected, "{label}");
    }
}
