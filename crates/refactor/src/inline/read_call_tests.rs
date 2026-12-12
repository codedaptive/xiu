use super::call_text::CallText;
use super::language::Language::{Python, Rust};
use super::read_call::read_call;
use super::CallPlace;

#[test]
fn read_call_rows() {
    for (label, language, input, start, end, statement) in [
        ("qualified statement", Rust, "{\n a::b::f () ;", 3, 13, true),
        ("tail value", Rust, "{ f() }", 2, 5, false),
        ("after statement", Rust, "g();\tf();", 5, 8, true),
        ("indented", Python, "x\n  f() \r\n", 4, 7, true),
        ("final line", Python, "f()", 0, 3, true),
        ("suffix", Python, "f() + 1", 0, 3, false),
        ("prefix", Python, "x = f()", 4, 7, false),
    ] {
        let at = input.find('f').unwrap();
        let call = CallPlace { start_byte: at, end_byte: at + 1, verified: true, side_effects: false };
        let expected = CallText { start, end, args: vec![], statement };
        assert_eq!(read_call(input.as_bytes(), call, "f", language), Ok(expected), "{label}");
    }
}
