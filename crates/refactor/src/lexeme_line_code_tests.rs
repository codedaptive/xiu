// codechi:test zut
use crate::language::Language::{Go, Rust, TypeScript};
use crate::lexeme_line_code::lexeme_line_code;

#[test]
fn lexeme_line_code_rows() {
    let rows = [
        ("/* a /* b */ x", "/* a /* b */ x", Go, Some("x")),
        ("`//` // tail", "`//` // tail", Go, Some("`//`")),
        ("end */", "end */", Go, None),
        ("f() // c", "f() // c", TypeScript, Some("f()")),
        ("a /* c */ b", "a /* c */ b", TypeScript, Some("a  b")),
        (" */ x", " */ x", TypeScript, None),
        ("/* a", "/* a", TypeScript, None),
        ("raw string ending in backslash", r#"r"a\" // c"#, Rust, Some(r#"r"a\""#)),
        ("raw doc attribute", r#"#[doc = r"a\"] // note"#, Rust, Some(r#"#[doc = r"a\"]"#)),
        ("comment inside hashed raw string", r##"r#"a" // x"#"##, Rust, Some(r##"r#"a" // x"#"##)),
        ("raw byte string ending in backslash", r#"br"a\" // x"#, Rust, Some(r#"br"a\""#)),
        ("unterminated string", r#"let s = "abc // x"#, Rust, Some(r#"let s = "abc // x"#)),
        ("a trailing line comment", "use a::b; // c", Rust, Some("use a::b;")),
        ("a `//` inside a string", "#[doc = \"http://x\"]", Rust, Some("#[doc = \"http://x\"]")),
        ("a trailing block comment", "#[cfg(test)] /* n */", Rust, Some("#[cfg(test)]")),
        ("a block comment left open", "/* open", Rust, None),
        ("only a comment", "// only", Rust, Some("")),
        ("a comment ending in ']'", "use a::c; // see [docs]", Rust, Some("use a::c;")),
        ("a block comment between code", "a /* x */ b", Rust, Some("a  b")),
        ("the close of a block comment opened above", "   b */", Rust, None),
        ("an escaped quote in a string", "#[doc = \"a\\\" // b\"] // c", Rust, Some("#[doc = \"a\\\" // b\"]")),
        ("a quote char literal", "#[x('\"')] // c", Rust, Some("#[x('\"')]")),
        ("an escaped quote char literal", "#[x('\\\"')] // c", Rust, Some("#[x('\\\"')]")),
        ("nested block", "/* a /* b */ c */ #[x]", Rust, Some("#[x]")),
        ("outer block left open", "/* a /* b */ x", Rust, None),
        ("extra close", "/* a */ */", Rust, None),
    ];
    let failures: Vec<String> = rows.into_iter()
        .filter_map(|(name, line, language, expected)| {
            let answer = lexeme_line_code(line, language);
            (answer.as_deref() != expected).then(|| format!("row {name:?} {language:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
