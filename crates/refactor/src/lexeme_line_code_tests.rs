// codechi:test zut
use crate::language::Language::{Go, Rust, TypeScript};
use crate::lexeme_line_code::lexeme_line_code;

#[test]
fn lexeme_line_code_rows() {
    for (line, language, expected) in [
        ("/* a /* b */ x", Go, Some("x")),
        ("`//` // tail", Go, Some("`//`")),
        ("end */", Go, None),
        ("f() // c", TypeScript, Some("f()")),
        ("a /* c */ b", TypeScript, Some("a  b")),
        (" */ x", TypeScript, None),
        ("/* a", TypeScript, None),
    ] {
        assert_eq!(lexeme_line_code(line, language).as_deref(), expected, "{language:?}: {line}");
    }
}

#[test]
fn rust_lexeme_line_code_rows() {
    let rows: [(&str, &str, Option<&str>); 19] = [
        ("raw string ending in backslash", r#"r"a\" // c"#, Some(r#"r"a\""#)),
        ("raw doc attribute", r#"#[doc = r"a\"] // note"#, Some(r#"#[doc = r"a\"]"#)),
        ("comment inside hashed raw string", r##"r#"a" // x"#"##, Some(r##"r#"a" // x"#"##)),
        ("raw byte string ending in backslash", r#"br"a\" // x"#, Some(r#"br"a\""#)),
        ("unterminated string", r#"let s = "abc // x"#, Some(r#"let s = "abc // x"#)),
        ("a trailing line comment", "use a::b; // c", Some("use a::b;")),
        ("a `//` inside a string", "#[doc = \"http://x\"]", Some("#[doc = \"http://x\"]")),
        ("a trailing block comment", "#[cfg(test)] /* n */", Some("#[cfg(test)]")),
        ("a block comment left open", "/* open", None),
        ("only a comment", "// only", Some("")),
        ("a comment ending in ']'", "use a::c; // see [docs]", Some("use a::c;")),
        ("a block comment between code", "a /* x */ b", Some("a  b")),
        ("the close of a block comment opened above", "   b */", None),
        ("an escaped quote in a string", "#[doc = \"a\\\" // b\"] // c", Some("#[doc = \"a\\\" // b\"]")),
        ("a quote char literal", "#[x('\"')] // c", Some("#[x('\"')]")),
        ("an escaped quote char literal", "#[x('\\\"')] // c", Some("#[x('\\\"')]")),
        ("nested block", "/* a /* b */ c */ #[x]", Some("#[x]")),
        ("outer block left open", "/* a /* b */ x", None),
        ("extra close", "/* a */ */", None),
    ];
    let failures: Vec<String> = (rows.into_iter())
        .filter_map(|(name, line, expected)| {
            let answer = lexeme_line_code(line, Rust);
            (answer.as_deref() != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
