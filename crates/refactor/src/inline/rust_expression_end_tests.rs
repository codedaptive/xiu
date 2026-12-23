// codechi:test zut
use super::rust_expression_end::rust_expression_end;

#[test]
fn rust_expression_end_rows() {
    type Row<'a> = (&'a str, &'a [(&'a str, usize)], usize);
    let rows: &[Row] = &[
        ("First outer comma ends the expression", &[("f", 1), ("(", 1), ("a", 2), (",", 2), ("b", 2),
            (")", 1), (",", 1), ("c", 1), (",", 1)], 6),
        ("Semicolon ends the expression", &[("a", 1), (";", 1), ("b", 1)], 1),
        ("Lower depth ends the expression", &[("a", 1), (")", 0), (";", 0)], 1),
        ("No delimiter reaches the end", &[("a", 1), ("+", 1), ("b", 1)], 3),
        ("Closure comma is internal", &[("|", 1), ("a", 1), (",", 1), ("b", 1), ("|", 1), ("a", 1), (",", 1)], 6),
        ("Async move preserves the header", &[("async", 1), ("move", 1), ("|", 1), ("a", 1),
            (",", 1), ("b", 1), ("|", 1), ("a", 1), (";", 1)], 8),
        ("Mutable borrow preserves the header", &[("&", 1), ("mut", 1), ("|", 1), ("a", 1),
            (",", 1), ("b", 1), ("|", 1), ("b", 1)], 8),
        ("Return preserves the header", &[("return", 1), ("|", 1), ("a", 1), (",", 1),
            ("b", 1), ("|", 1), ("a", 1), (";", 1)], 7),
        ("Nested closure skips both headers", &[("|", 1), ("a", 1), ("|", 1), ("|", 1), ("b", 1),
            ("|", 1), ("->", 1), ("Pair", 1), ("<", 1), ("A", 1), (",", 1), ("B", 1), (">", 1),
            ("{", 1), ("a", 2), ("}", 1), (",", 1)], 16),
        ("Return type comma is internal", &[("->", 1), ("Map", 1), ("<", 1), ("A", 1), (",", 1),
            ("B", 1), (">", 1), ("{", 1), ("x", 2), ("}", 1), (";", 1)], 10),
        ("Turbofish comma is internal", &[("f", 1), ("::", 1), ("<", 1), ("A", 1), (",", 1),
            ("B", 1), (">", 1), (",", 1)], 7),
        ("Leading angle protects nested arguments", &[("<", 1), ("Pair", 1), ("<", 1), ("A", 1),
            (",", 1), ("B", 1), (">", 1), (">", 1), ("::", 1), ("new", 1), (",", 1)], 10),
        ("Comparison ends at the comma", &[("a", 1), ("<", 1), ("b", 1), (",", 1), ("c", 1)], 3),
    ];
    for &(label, tokens, expected) in rows {
        assert_eq!(rust_expression_end(tokens, 0, 1), expected, "{label}");
    }
}
