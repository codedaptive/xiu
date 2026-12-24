// codechi:test zit
use super::inline_language::InlineLanguage;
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
        (InlineLanguage::Rust, "a + STEP", Err("names `STEP`, which may not be in scope at b.rs line 1".into())),
        (InlineLanguage::Rust, "vec![a]", Ok(())),
        (InlineLanguage::Rust, "items.map(|i| i + a)", Ok(())),
        (InlineLanguage::Rust, "items.map(|i| i) + i", Err("names `i`, which may not be in scope at b.rs line 1".into())),
        (InlineLanguage::Rust, "match a { Some(v) => v, None => 0 }", Ok(())),
        (InlineLanguage::Python, "[i * a for i in range(3)]", Ok(())),
        (InlineLanguage::Python, "lambda k: k + a", Ok(())),
    ] {
        let forms = if language == InlineLanguage::Rust { rust_forms(body) } else { python_forms(body) }.unwrap();
        assert_eq!(check_names(body, &params, &forms, language, "b.rs line 1"), expected, "{body}");
    }
}
