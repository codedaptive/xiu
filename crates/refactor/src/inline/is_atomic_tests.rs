// codechi:test zit
use super::inline_language::InlineLanguage::{Python, Rust};
use super::is_atomic::is_atomic;

#[test]
fn is_atomic_rows() {
    for (label, language, text, expected) in [
        ("name", Rust, "x", true),
        ("path", Rust, "m::f(x)", true),
        ("qualified", Rust, "a::b::c", true),
        ("tuple", Rust, "p.0.1", true),
        ("try", Rust, "f(x)?.y", false),
        ("bare try", Rust, "x?", false),
        ("float", Rust, "1.5", true),
        ("suffix", Rust, "1_000u64", true),
        ("decimal exponent", Rust, "2.5e-3", true),
        ("string", Rust, "\"s\"", true),
        ("char", Rust, "'+'", true),
        ("raw", Rust, "br#\"a b\"#", true),
        ("array", Rust, "[a, b][0]", true),
        ("nested", Rust, "f([a, { b }], ')')", true),
        ("postfix whitespace", Rust, "f (x)", false),
        ("path whitespace", Rust, "a:: b", false),
        ("cast", Rust, "x as u8", false),
        ("borrow", Rust, "&x", false),
        ("negation", Rust, "!x", false),
        ("macro", Rust, "f!(x)", false),
        ("block", Rust, "{x}", false),
        ("open group", Rust, "f([x]", false),
        ("incomplete path", Rust, "a::", false),
        ("open raw", Rust, "r#\"x\"", false),
        ("hex difference", Rust, "0xfe-1", false),
        ("trim", Python, "  x\n", true),
        ("attribute", Python, "a.b", true),
        ("call", Python, "f(x)", true),
        ("slice attribute", Python, "a[0].c", true),
        ("group", Python, "(a + b)", true),
        ("multiline call", Python, "f(\nx,\ny\n)", true),
        ("nested quotes", Python, "a[')'].b()", true),
        ("triple", Python, "'''a\n+b'''", true),
        ("prefix", Python, "f'{x}'", true),
        ("fraction", Python, ".5", true),
        ("empty", Python, "", false),
        ("sum", Python, "a + b", false),
        ("negative", Python, "-1", false),
        ("logical not", Python, "not x", false),
        ("conditional", Python, "a if c else b", false),
        ("after group", Python, "(a)+b", false),
        ("gap", Python, "a. b", false),
        ("mismatch", Python, "([)]", false),
        ("open quote", Python, "f('x)", false),
        ("two literals", Python, "'a' 'b'", false),
        ("no try", Python, "x?", false),
        ("no path", Python, "a::b", false),
    ] {
        assert_eq!(is_atomic(text, language), expected, "{label}");
    }
}
