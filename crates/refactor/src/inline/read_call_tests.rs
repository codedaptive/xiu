// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};
use super::call_text::CallText;
use super::read_call::read_call;
use super::CallPlace;

#[test]
fn read_call_rows() {
    for (label, language, input, start, end, statement) in [
        ("go block", Go, "{ f() }", 2, 5, true),
        ("go next line", Go, "{ g()\n f()\n}", 7, 10, true),
        ("go value", Go, "n :=\n f()", 6, 9, false),
        ("swift statement", Swift, "f() // note", 0, 3, true),
        ("swift continuation", Swift, "f()\n  .value", 0, 3, false),
        ("typescript block", TypeScript, "{ f(); }", 2, 5, true),
        ("tsx content", TypeScript, "<p>{f()}</p>", 4, 7, false),
        ("tsx attribute", TypeScript, "<p n={f()}/>", 6, 9, false),
        ("typescript group", TypeScript, "x = (\n f()\n)", 7, 10, false),
        ("typescript continued", TypeScript, "f() // note\n + 2", 0, 3, false),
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
    for (label, language, input, start, end, arg, statement) in [
        ("range", Rust, "x = 0..f(1)", 7, 11, 9..10, false),
        ("rust comment", Rust, "// Double it.\nf(x);", 14, 18, 16..17, true),
        ("unclosed block comment", Rust, "/* x .\nf(1)", 7, 11, 9..10, false),
        ("comment after equals", Rust, "let v = // note;\nf(1);", 17, 21, 19..20, false),
        ("python comment", Python, "# Log it.\nf(x)", 10, 14, 12..13, true),
    ] {
        let call = CallPlace { start_byte: start, end_byte: start + 1, verified: true, side_effects: false };
        let expected = CallText { start, end, args: vec![arg], statement };
        assert_eq!(read_call(input.as_bytes(), call, "f", language), Ok(expected), "{label}");
    }
    for (language, input) in [
        (Rust, "x.\nf(1)"),
        (Rust, "x. /* a /* b */ c */ f(1)"),
        (Rust, "\"//\".f(1)"),
        (Python, "(x.\nf(1))"),
    ] {
        let at = input.find('f').unwrap();
        let call = CallPlace { start_byte: at, end_byte: at + 1, verified: true, side_effects: false };
        assert_eq!(
            read_call(input.as_bytes(), call, "f", language),
            Err("is a method call, which is not supported yet".into()),
            "multiline method {language:?}"
        );
    }
}
