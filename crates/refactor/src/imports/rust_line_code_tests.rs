// codechi:test zut
// Tests for rust_line_code.

use super::rust_line_code::rust_line_code;

#[test]
fn rust_line_code_rows() {
    let rows: [(&str, &str, Option<&str>); 11] = [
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
    ];
    let failures: Vec<String> = (rows.into_iter())
        .filter_map(|(name, line, expected)| {
            let answer = rust_line_code(line);
            (answer.as_deref() != expected).then(|| format!("row {name:?}: {answer:?} != {expected:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
