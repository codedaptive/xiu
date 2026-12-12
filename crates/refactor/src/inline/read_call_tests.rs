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
        ("open group", Python, "x = 3 * (\n    f()\n)", 14, 17, false),
        ("continued", Python, "x = \\\nf()", 6, 9, false),
        ("comment", Python, "f()  # note", 0, 3, true),
        ("ignored brackets", Python, "'(' # [\nf()", 8, 11, true),
        ("suffix", Python, "f() + 1", 0, 3, false),
        ("prefix", Python, "x = f()", 4, 7, false),
    ] {
        let at = input.find('f').unwrap();
        let call = CallPlace { start_byte: at, end_byte: at + 1, verified: true, side_effects: false };
        let expected = CallText { start, end, args: vec![], statement };
        assert_eq!(read_call(input.as_bytes(), call, "f", language), Ok(expected), "{label}");
    }
    for (language, input) in [(Rust, "x.\nf(1)"), (Python, "(x.\nf(1))")] {
        let at = input.find('f').unwrap();
        let call = CallPlace { start_byte: at, end_byte: at + 1, verified: true, side_effects: false };
        assert_eq!(
            read_call(input.as_bytes(), call, "f", language),
            Err("is a method call, which is not supported yet".into()),
            "multiline method {language:?}"
        );
    }
}
