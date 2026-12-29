// codechi:test zut
use super::tokenize::tokenize;
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};

#[test]
fn tokenize_rows() {
    for (language, text, expected) in [
        (Rust, "|a| a + b", Ok((
            vec![("|", 0), ("a", 0), ("|", 0), ("a", 0), ("+", 0), ("b", 0)],
            vec![0..1, 1..2, 2..3, 4..5, 6..7, 8..9],
        ))),
        (Rust, "x::y(\"s\")", Ok((
            vec![("x", 0), ("::", 0), ("y", 0), ("(", 0), ("\"", 1), (")", 0)],
            vec![0..1, 1..3, 3..4, 4..5, 5..8, 8..9],
        ))),
        (Python, "[i for i in xs]", Ok((
            vec![("[", 0), ("i", 1), ("for", 1), ("i", 1), ("in", 1), ("xs", 1), ("]", 0)],
            vec![0..1, 1..2, 3..6, 7..8, 9..11, 12..14, 14..15],
        ))),
        (Python, "(y := f(x))", Ok((
            vec![("(", 0), ("y", 1), (":=", 1), ("f", 1), ("(", 1), ("x", 2), (")", 1), (")", 0)],
            vec![0..1, 1..2, 3..5, 6..7, 7..8, 8..9, 9..10, 10..11],
        ))),
        (Python, " x\n", Ok((
            vec![(" ", 0), ("x", 0), ("\n", 0)],
            vec![0..0, 1..2, 2..2],
        ))),
        (Python, "'a", Err("an unclosed string".to_owned())),
        (Go, "x := `a`", Ok((
            vec![("x", 0), (":=", 0), ("\"", 0)], vec![0..1, 2..4, 5..8],
        ))),
        (Swift, "{x in x}", Ok((
            vec![("{", 0), ("x", 1), ("in", 1), ("x", 1), ("}", 0)], vec![0..1, 1..2, 3..5, 6..7, 7..8],
        ))),
        (TypeScript, "$v => $v", Ok((
            vec![("$v", 0), ("=>", 0), ("$v", 0)], vec![0..2, 3..5, 6..8],
        ))),
        (Rust, "r#if", Ok((vec![("r", 0), ("#", 0), ("if", 0)], vec![0..1, 1..2, 2..4]))),
        (Swift, "$await #await é\u{2003}await", Ok((
            vec![("$", 0), ("await", 0), ("#", 0), ("await", 0), ("é\u{2003}await", 0)],
            vec![0..1, 1..6, 7..8, 8..13, 14..24],
        ))),
        (Swift, r#"`await` + "\(v)""#, Ok((
            vec![("`", 0), ("await", 0), ("`", 0), ("+", 0), ("\"", 0)],
            vec![0..1, 1..6, 6..7, 8..9, 10..16],
        ))),
        (TypeScript, "$await #await `x${v}`", Ok((
            vec![("$await", 0), ("#", 0), ("await", 0), ("\"", 0)], vec![0..6, 7..8, 8..13, 14..21],
        ))),
        (TypeScript, "x /* skip */ => 'await'", Ok((
            vec![("x", 0), ("=>", 0), ("\"", 0)], vec![0..1, 13..15, 16..23],
        ))),
        (TypeScript, "await /*", Ok((vec![("await", 0)], std::iter::once(0..5).collect()))),
    ] {
        assert_eq!(tokenize(text, language), expected, "{text:?}");
    }
}
