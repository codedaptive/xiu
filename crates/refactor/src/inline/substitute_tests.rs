// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};
use super::substitute::substitute;
use super::{python_forms::python_forms, rust_forms::rust_forms};
use ting::InlineParam;

#[test]
fn substitute_receiver_and_argument() {
    for (language, receiver, written, body, argument, expected) in [
        (Go, "c", "c Counter", "c.x + x + c.c", "n", "item.x + n + item.c"),
        (Go, "c", "c Counter", "c.read(x, `x`)", "&n", "item.read((&n), `x`)"),
        (Swift, "self", "", "self.read(x: x) + self.x", "n", "item.read(x: n) + item.x"),
        (TypeScript, "this", "", "this.x + x", "n as T", "item.x + (n as T)"),
        (TypeScript, "this", "", "this.x + x.toFixed()", ".5", "item.x + (.5).toFixed()"),
        (TypeScript, "this", "", "this.read({x: x, other: $x})", "n", "item.read({x: n, other: $x})"),
    ] {
        let params = [
            InlineParam { name: Some(receiver.into()), text: written.into() },
            InlineParam { name: Some("x".into()), text: "x".into() },
        ];
        let args = ["item".into(), argument.into()];
        assert_eq!(substitute(body, &params, &args, &[], language), Ok(expected.into()), "{body}");
    }
}

#[test]
fn substitute_rows() {
    let params = [InlineParam { name: Some("v".into()), text: "v".into() }];
    for (label, language, body, arg, expected) in [
        ("rust closure", Rust, "f(|v| v) + v", "x", "f(|v| v) + x"),
        ("rust match", Rust, "match o { Some(v) => v, None => v }", "x", "match o { Some(v) => v, None => x }"),
        ("rust if let", Rust, "if let Some(v) = v { v } else { v }", "x", "if let Some(v) = x { v } else { x }"),
        ("python comprehension", Python, "[v for v in xs] + [v]", "x", "[v for v in xs] + [x]"),
        ("python lambda", Python, "(lambda v: v)(v)", "x", "(lambda v: v)(x)"),
        ("first iterable", Python, "[v for v in v]", "x", "[v for v in x]"),
        ("literal and field", Python, "('v', v.v, v2)", "x", "('v', x.v, v2)"),
        ("macro not inequality", Rust, "v !(v) && v != 0", "x", "v !(x) && x != 0"),
        ("keyword", Python, "f(v=v)", "x", "f(v=x)"),
        ("range", Rust, "0..v", "x", "0..x"),
        ("integer range start", Rust, "v..10", "5", "5..10"),
        ("label", Rust, "P { v: v }", "x", "P { v: x }"),
        ("integer method", Python, "v.bit_length()", "5", "(5).bit_length()"),
        ("integer receiver", Rust, "v .pow(2)", "5", "(5) .pow(2)"),
    ] {
        let forms = if language == Rust { rust_forms(body) } else { python_forms(body) }.unwrap();
        assert_eq!(substitute(body, &params, &[arg.into()], &forms, language), Ok(expected.into()), "{label}");
    }
}
