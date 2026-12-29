use super::swift_tokens::swift_tokens;

#[test]
fn swift_tokens_rows() {
    let rows: [(&str, &[(&str, u32)]); 4] = [
        (
            "let a = b.c // x\n/* y\n */ f(a)",
            &[("let", 1), ("a", 1), ("=", 1), ("b", 1), (".", 1), ("c", 1),
                ("f", 3), ("(", 3), ("a", 3), (")", 3)],
        ),
        (
            r#""x \(f(a, b.c)) y" + z"#,
            &[("\"", 1), ("(", 1), ("f", 1), ("(", 1), ("a", 1), (",", 1), ("b", 1), (".", 1),
                ("c", 1), (")", 1), (")", 1), ("+", 1), ("z", 1)],
        ),
        (r#""\\(v)" w"#, &[("\"", 1), ("w", 1)]),
        (
            "\"\"\"\n\\(v)\n\"\"\" w",
            &[("\"", 1), ("(", 1), ("v", 1), (")", 1), ("w", 3)],
        ),
    ];
    for (text, expected) in rows {
        assert_eq!(swift_tokens(text), expected, "{text:?}");
    }
}
