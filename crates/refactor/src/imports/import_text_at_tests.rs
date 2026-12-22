// codechi:test zit
// Tests for import_text_at.

use super::import_text_at::import_text_at;
use crate::{ImportLine, ImportRefusal};

// One row: name, Ting's line and text, the file's lines, the expected text or refusal.
type Row = (&'static str, usize, &'static str, &'static [&'static str], Result<&'static str, ImportRefusal>);

#[test]
fn import_text_at_rows() {
    let unmatched = |line| Err(ImportRefusal::UnsafeForm { line, form: "an import that does not match the file" });
    let rows: [Row; 7] = [
        (
            "indentation and comment from the file",
            2,
            "use a::b;",
            &["fn f() {", "    use a::b; // c"],
            Ok("    use a::b; // c"),
        ),
        (
            "several lines, '\\r' taken off",
            1,
            "use a::{\n    b,\n};",
            &["use a::{\r", "    b,\r", "};\r", "x"],
            Ok("use a::{\n    b,\n};"),
        ),
        ("another import at the line", 1, "use a::b;", &["use a::c;"], unmatched(1)),
        (
            "an attribute on the use's own line",
            1,
            "use a::b;",
            &["#[cfg(test)] use a::b;"],
            Err(ImportRefusal::UnsafeForm { line: 1, form: "an attributed use" }),
        ),
        ("past the file's end", 2, "use a::{\n    b,\n};", &["", "use a::{", "    b,"], unmatched(2)),
        ("line 0", 0, "use a::b;", &["use a::b;"], unmatched(0)),
        ("Ting's text trimmed", 1, "  from m import x", &["from m import x  # noqa"], Ok("from m import x  # noqa")),
    ];
    for (name, line, text, file, expected) in rows {
        let (names, from) = (vec!["b".to_string()], Some("a".to_string()));
        let import = ImportLine { line, text: text.to_string(), names, from };
        let expected = expected.map(|text| ImportLine { text: text.to_string(), ..import.clone() });
        assert_eq!(import_text_at(&import, file), expected, "{name}");
    }
}
