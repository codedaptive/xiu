// codechi:test zut
use super::code_tokens::code_tokens;
use super::inline_language::InlineLanguage::{Swift, TypeScript};

#[test]
fn code_tokens_rows() {
    for (language, body, expected, expressions) in [
        (Swift, "$await #await é\u{2003}await", Some(vec!["$await", "#await", "é", "await"]), vec![]),
        (Swift, r#"`await` + "\(v)""#, Some(vec!["`", "await", "`", "+", r#""\(v)""#]), vec!["v"]),
        (TypeScript, "$await #await `x${v}`", Some(vec!["$await", "#await", "`x${v}`"]), vec!["v"]),
        (TypeScript, "x /* skip */ => 'await'", Some(vec!["x", "=", ">", "'await'"]), vec![]),
        (TypeScript, "x => /[/]await/g", Some(vec!["x", "=", ">", "/[/]await/", "g"]), vec![]),
        (TypeScript, "await /*", None, vec![]),
    ] {
        let mut pending = Vec::new();
        assert_eq!(code_tokens(body, language, &mut pending), expected, "{body:?}");
        assert_eq!(pending, expressions, "{body:?}");
    }
}
