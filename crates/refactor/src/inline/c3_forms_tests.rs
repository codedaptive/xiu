// codechi:test zut
use super::c3_forms::c3_forms;
use super::form::Form;
use super::inline_language::InlineLanguage::{Go, Swift, TypeScript};

#[test]
fn c3_forms_rows() {
    for (language, text, expected) in [
        (Go, "c.value + x", Ok(vec![])),
        (Go, "`func(x) { x }`", Ok(vec![])),
        (Swift, "self.value + x", Ok(vec![])),
        (TypeScript, "this.value + x", Ok(vec![])),
        (TypeScript, "items.map(v => v.x) + v", Ok(vec![Form {
            names: vec!["v".into()], scopes: Vec::from([10..18]), call_site: false,
        }])),
        (Swift, "xs.map { v in v.x } + v", Ok(vec![Form {
            names: vec!["v".into()], scopes: Vec::from([7..19]), call_site: false,
        }])),
        (TypeScript, "items.map(({x}) => x)", Err("a binding form refactor cannot read")),
        (TypeScript, "<b>x</b>", Err("an ambiguous literal")),
        (TypeScript, "/x/.test(x)", Err("an ambiguous literal")),
        (Swift, "items.map { $0.x }", Err("a binding form refactor cannot read")),
        (Go, "func(x int) int { return x }", Err("a binding form refactor cannot read")),
    ] {
        assert_eq!(c3_forms(text, language), expected.map_err(str::to_owned), "{text}");
    }
}
