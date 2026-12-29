// codechi:test zut
use super::free_identifiers::free_identifiers;
use super::inline_language::InlineLanguage::{Swift, TypeScript};

#[test]
fn free_identifiers_format_rows() {
    for (label, language, text, expected) in [
        ("swift interpolation", Swift, r#""\(v)""#, Err("a format string")),
        ("swift escaped marker", Swift, r#""\\(v)""#, Ok(vec![])),
        ("swift raw expression", Swift, r##"#"\#(await f())"#"##, Err("a format string")),
        ("swift raw text", Swift, r##"#"await f()"#"##, Ok(vec![])),
        ("swift raw capture", Swift, r###"##"\##(v)"##"###, Err("a format string")),
        ("swift unmatched hashes", Swift, r###"é + ##"水 \#(v)"## + z"###, Ok(vec![0..2, 23..24])),
        ("template", TypeScript, "`${v}`", Err("a format string")),
        ("escaped template marker", TypeScript, r"é + `\${v}` + 水", Ok(vec![0..2, 15..18])),
    ] {
        assert_eq!(free_identifiers(text, language), expected.map_err(String::from), "{label}");
    }
}
