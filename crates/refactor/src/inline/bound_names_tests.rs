// codechi:test zit
use super::inline_language::InlineLanguage;
use super::bound_names::bound_names;

#[test]
fn dispatches_by_language() {
    for (text, language, expected) in [
        ("let x = 1; let x = 2;", InlineLanguage::Rust, vec!["x"]),
        ("lambda x: x + y", InlineLanguage::Python, vec!["x"]),
        ("func run(x int) { y, z := f(x) }", InlineLanguage::Go, vec!["x", "y", "z"]),
        ("func run(label x: Int) { let y = f(x) }", InlineLanguage::Swift, vec!["x", "y"]),
        ("function run(x: number) { const $y = x; }", InlineLanguage::TypeScript, vec!["x", "$y"]),
        ("const hidden = 7; const result = add(2);", InlineLanguage::TypeScript, vec![]),
    ] {
        assert_eq!(bound_names(text, language, false).unwrap(), expected, "{text}");
    }
}
