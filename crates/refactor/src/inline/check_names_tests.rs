// codechi:test zit
use crate::language::Language;
use super::check_names::check_names;
use super::{python_forms::python_forms, rust_forms::rust_forms};
use ting::InlineParam;

#[test]
fn check_names_rows() {
    let params = [
        InlineParam { name: Some("a".into()), text: "a".into() },
        InlineParam { name: Some("items".into()), text: "items".into() },
    ];
    for (language, body, expected) in [
        (Language::Rust, "a + STEP", Err("names `STEP`, which may not be in scope at b.rs line 1".into())),
        (Language::Rust, "vec![a]", Ok(())),
        (Language::Rust, "items.map(|i| i + a)", Ok(())),
        (Language::Rust, "items.map(|i| i) + i", Err("names `i`, which may not be in scope at b.rs line 1".into())),
        (Language::Rust, "match a { Some(v) => v, None => 0 }", Ok(())),
        (Language::Python, "[i * a for i in range(3)]", Ok(())),
        (Language::Python, "lambda k: k + a", Ok(())),
    ] {
        let forms = if language == Language::Rust { rust_forms(body) } else { python_forms(body) }.unwrap();
        assert_eq!(check_names(body, &params, &forms, language, "b.rs line 1"), expected, "{body}");
    }
}
