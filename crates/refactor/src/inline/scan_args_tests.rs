// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};
use super::scan_args::scan_args;

#[test]
fn scan_args_rows() {
    for (label, language, text, open, expected) in [
        ("go raw string", Go, "(`a,b`, x)", 0, Ok((10, vec![1..6, 8..9]))),
        ("swift labeled", Swift, "(by: 2)", 0, Ok((7, vec![1..6; 1]))),
        ("typescript dollar", TypeScript, "($add())", 0, Ok((8, vec![1..7; 1]))),
        ("nested method", TypeScript, "(item.add(1))", 0, Err("another call of `add`")),
        ("empty", Rust, "()", 0, Ok((2, vec![]))),
        ("only spaces", Python, "( \n )", 0, Ok((5, vec![]))),
        ("absolute bytes", Rust, "add(é, x);", 3, Ok((10, vec![4..6, 8..9]))),
        ("trailing", Rust, "(x, y, )", 0, Ok((8, vec![1..2, 4..5]))),
        (
            "nested commas",
            Rust,
            "( [1,2], {x,y}, g(a,b) )",
            0,
            Ok((24, vec![2..7, 9..14, 16..22])),
        ),
        (
            "multiline",
            Python,
            "(\n  x,\n y,\n)",
            0,
            Ok((12, vec![4..5, 8..9])),
        ),
        ("keyword", Python, "(key = x)", 0, Ok((9, vec![1..8; 1]))),
        ("char comma", Rust, "(',', x)", 0, Ok((8, vec![1..4, 6..7]))),
        ("raw close", Rust, "(r#\"),\"#)", 0, Ok((9, vec![1..8; 1]))),
        ("unequal", Rust, "(x!=y)", 0, Ok((6, vec![1..5; 1]))),
        ("triple", Python, "('''),''')", 0, Ok((10, vec![1..9; 1]))),
        ("format", Python, "(f'{x},')", 0, Ok((9, vec![1..8; 1]))),
        ("quoted call", Python, "('add()')", 0, Ok((9, vec![1..8; 1]))),
        ("suffix", Python, "(readd(x))", 0, Ok((10, vec![1..9; 1]))),
        ("prefix", Rust, "(add2(x))", 0, Ok((9, vec![1..8; 1]))),
        ("not called", Rust, "(add)", 0, Ok((5, vec![1..4; 1]))),
        ("missing end", Rust, "(a", 0, Err("unbalanced brackets")),
        ("wrong close", Python, "([x)]", 0, Err("unbalanced brackets")),
        ("crossed", Rust, "({[}])", 0, Err("unbalanced brackets")),
        ("raw open", Rust, "(r#\"x\")", 0, Err("an unclosed string")),
        ("quote open", Python, "('x)", 0, Err("an unclosed string")),
        ("line", Rust, "(x // y\n)", 0, Err("a comment")),
        ("block", Rust, "(/*x*/ y)", 0, Err("a comment")),
        ("hash", Python, "(x # y\n)", 0, Err("a comment")),
        ("macro", Rust, "(vec![1,2])", 0, Err("a macro")),
        ("empty first", Rust, "(,)", 0, Err("an empty argument")),
        ("empty middle", Python, "(a,,b)", 0, Err("an empty argument")),
        ("spaces only", Rust, "(a, ,)", 0, Err("an empty argument")),
        ("nested call", Rust, "(add(x))", 0, Err("another call of `add`")),
        ("nested spaced", Python, "(g(add (x)))", 0, Err("another call of `add`")),
    ] {
        assert_eq!(scan_args(text.as_bytes(), open, "add", language), expected.map_err(String::from), "{label}");
    }
}
