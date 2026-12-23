// codechi:test zut
use super::rust_pattern_names::rust_pattern_names;

#[test]
fn rust_pattern_names_rows() {
    type Row<'a> = (&'a str, &'a [(&'a str, usize)], Result<Vec<String>, String>);
    let rows: &[Row] = &[
        ("Lowercase name binds", &[("x", 0)], Ok(vec!["x".into()])),
        ("Underscore prefix binds", &[("_x", 0)], Ok(vec!["_x".into()])),
        ("Wildcard and modifiers do not bind", &[("_", 0), ("ref", 0), ("mut", 0), ("x", 0)], Ok(vec!["x".into()])),
        ("Standard variants do not bind", &[("Some", 0), ("None", 0), ("Ok", 0), ("Err", 0)], Ok(vec![])),
        ("Booleans do not bind", &[("true", 0), ("false", 0)], Ok(vec![])),
        ("Neither path segment binds", &[("color", 0), ("::", 0), ("Red", 0)], Ok(vec![])),
        ("Struct name does not bind", &[("Point", 0), ("{", 0), ("}", 0)], Ok(vec![])),
        ("Tuple constructor does not bind", &[("Pair", 0), ("(", 0), (")", 0)], Ok(vec![])),
        ("Macro name does not bind", &[("pat", 0), ("!", 0), ("(", 0), (")", 0)], Ok(vec![])),
        ("Field binds its value not its label", &[("{", 0), ("x", 1), (":", 1), ("px", 1), ("}", 0)], Ok(vec!["px".into()])),
        ("Annotation ends at the outer comma", &[("x", 0), (":", 0), ("impl", 0), ("Trait", 0), ("<", 0), ("K", 0),
            (",", 0), ("V", 0), (">", 0), ("+", 0), ("Send", 0), (",", 0), ("y", 0)], Ok(vec!["x".into(), "y".into()])),
        ("Generic arguments do not bind", &[("<", 0), ("T", 0), (">", 0), ("::", 0), ("A", 0)], Ok(vec![])),
        ("At pattern permits uppercase", &[("X", 0), ("@", 0), ("_", 0)], Ok(vec!["X".into()])),
        ("Numbers and punctuation do not bind", &[("1", 0), ("..", 0), ("5", 0)], Ok(vec![])),
        ("Bare uppercase is refused", &[("Red", 0)], Err("a pattern name refactor cannot read".into())),
    ];
    for (label, tokens, expected) in rows {
        assert_eq!(rust_pattern_names(tokens, 0), *expected, "{label}");
    }
}
