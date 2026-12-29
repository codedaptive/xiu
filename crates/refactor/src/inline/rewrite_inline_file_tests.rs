// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift};
use super::inline_body::InlineBody;
use super::read_inline_body::read_inline_body;
use super::rewrite_inline_file::rewrite_inline_file;
use super::{CallPlace, InlineFile, InlineRefusal, InlineRefusalKind, InlineRequest, InlineRewrite};
use ting::InlineParam;

#[test]
fn receiver_and_label_are_consumed_only_for_a_method() {
    for (language, source, input, first, second, output) in [
        (Swift, "func f(by x: Int) { self.log(x) }", "item.f(by: 2);\n", ("self", ""), ("x", "by x: Int"), Some("item.log(2);\n")),
        (Go, "func f(c Counter, x int) { c.log(x) }", "item.f(2)\n", ("c", "c Counter"), ("x", "x int"), None),
    ] {
        let file = InlineFile {
            path: "a".into(), content: input.as_bytes().to_vec(),
            calls: vec![CallPlace { start_byte: 5, end_byte: 6, verified: true, side_effects: false }],
        };
        let request = InlineRequest {
            name: "f".into(), definition_source: source.into(), ..InlineRequest::default()
        };
        let params = [first, second].map(|(name, text)| InlineParam { name: Some(name.into()), text: text.into() });
        let body = InlineBody::Statement(format!("{}.log(x)", first.0));
        let result = rewrite_inline_file(&file, &request, &body, &params, language, true, None);
        assert_eq!(result.ok().map(|r| r.content), output.map(|s| s.as_bytes().to_vec()), "{source}");
    }
}

#[test]
fn rewrite_inline_file_rows() {
    let at = |start_byte| CallPlace { start_byte, end_byte: start_byte + 1, verified: true, side_effects: false };
    let inc = |input: &str| {
        let start = input.find("inc(").unwrap();
        vec![CallPlace { end_byte: start + 3, ..at(start) }]
    };
    let captured = "fn g(v: u8) -> u8 {\n    f(v)\n}\n";
    let safe = "let y = f(k);\n";
    let nested = "{ fn h(v: u8) -> u8 { v } h(x) }";
    assert_eq!(
        read_inline_body("fn f(x: u8) -> u8 { { fn h(v: u8) -> u8 { v } h(x) } }", nested, Rust),
        Ok(InlineBody::Value(nested.into())),
    );
    let x = &[InlineParam { name: Some("x".into()), text: "x".into() }][..];
    let glob = "from math import *\ndef g(y):\n    return inc(y)\n";
    let imported_macro = "use other::vec;\nfn g() { inc(1); }";
    let parent_glob = "use super::*;\nfn g() { inc(1); }";
    let module_builtin = "max = 10\ndef g(y):\n    return inc(y)\n";
    let builtin = "def g(y):\n    len = 3\n    return inc(y)\n";
    let py_local = "STEP = 1\ndef g(y):\n    STEP = 2\n    return inc(y)\n";
    let block_const = "fn g() { const STEP: i32 = 2; inc(1); }";
    let local = "fn g() { let STEP = 2; inc(1); }";
    let constant = "const STEP: i32 = 1;\nfn g() { let n = inc(1); }";
    let module = "STEP = 1\ndef g(y):\n    return inc(y)\n";
    let a = &[InlineParam { name: Some("a".into()), text: "a".into() }][..];
    let p = &[InlineParam { name: Some("p".into()), text: "p".into() }][..];
    let y = &[InlineParam { name: Some("y".into()), text: "y".into() }][..];
    for (label, input, calls, name, body, params, language, definition, expected) in [
        ("closure", "f(q);", vec![at(0)], "f", "xs.map(|p| p) + p", p, Rust, true, Ok(("xs.map(|p| p) + q;", vec![1]))),
        ("match", "f(q);", vec![at(0)], "f", "match o { Some(p) => p, None => p }", p, Rust, true, Ok(("match o { Some(p) => p, None => q };", vec![1]))),
        ("if let", "f(q);", vec![at(0)], "f", "if let Some(p) = p { p } else { p }", p, Rust, true, Ok(("if let Some(p) = q { p } else { q };", vec![1]))),
        ("lambda", "f(q)\n", vec![at(0)], "f", "(lambda p: p)(p)", p, Python, true, Ok(("(lambda p: p)(q)\n", vec![1]))),
        ("list", "f(q)\n", vec![at(0)], "f", "[p for p in p]", p, Python, true, Ok(("[p for p in q]\n", vec![1]))),
        ("set", "f(q)\n", vec![at(0)], "f", "{p for p in p}", p, Python, true, Ok(("{p for p in q}\n", vec![1]))),
        ("dict", "f(q)\n", vec![at(0)], "f", "{p: p for p in p}", p, Python, true, Ok(("{p: p for p in q}\n", vec![1]))),
        ("generator", "f(q)\n", vec![at(0)], "f", "sum(p for p in p)", p, Python, true, Ok(("sum(p for p in q)\n", vec![1]))),
        ("walrus safe", "f(q)\n", vec![at(0)], "f", "(y := p) + y", p, Python, true, Ok(("(y := q) + y\n", vec![1]))),
        ("closure capture", "f(i);", vec![at(0)], "f", "xs.map(|i| i + p)", p, Rust, true, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(1),
            reason: "the body of `f` binds `i`, which an argument of the call at b.rs line 1 names".into(),
        })),
        ("walrus parameter", "f(1)\n", vec![at(0)], "f", "(y := 1) + y", y, Python, true, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: Some(1),
            reason: "the body of `f` binds `y` with `:=`, which is a parameter".into(),
        })),
        ("walrus named outside", "y = 0\nz = f(1)\n", vec![at(10)], "f", "(y := p) + y", p, Python, true, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: Some(2),
            reason: "the body of `f` binds `y` with `:=`, which the calling code names outside the call at b.py line 2".into(),
        })),
        ("no sites", "keep\n", vec![], "f", "1 + 2", &[][..], Rust, false, Ok(("keep\n", vec![]))),
        ("shared line and statement value", "f(); f();", vec![at(5), at(0)], "f", "1 + 2", &[], Rust, false,
            Ok(("1 + 2; 1 + 2;", vec![1]))),
        ("glob import", glob, inc(glob), "inc", "pow(a, 1)", a, Python, false, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: Some(3),
            reason: "the body of `inc` reads `pow`, which the calling code may bind at b.py line 3".into(),
        })),
        ("macro import", imported_macro, inc(imported_macro), "inc", "vec![a]", a, Rust, false, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(2),
            reason: "the body of `inc` reads `vec`, which the calling code may bind at b.rs line 2".into(),
        })),
        ("parent glob", parent_glob, inc(parent_glob), "inc", "drop(a)", a, Rust, false, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(2),
            reason: "the body of `inc` reads `drop`, which the calling code may bind at b.rs line 2".into(),
        })),
        ("module shadow elsewhere", module_builtin, inc(module_builtin), "inc", "max(a, 1)", a, Python, false,
            Err(InlineRefusal {
                kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: Some(3),
                reason: "the body of `inc` reads `max`, which the calling code may bind at b.py line 3".into(),
            })),
        ("builtin shadow elsewhere", builtin, inc(builtin), "inc", "len(a)", a, Python, false, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: Some(3),
            reason: "the body of `inc` reads `len`, which the calling code may bind at b.py line 3".into(),
        })),
        ("nested fn scope elsewhere", captured, vec![at(captured.find("f(").unwrap())], "f", nested, x, Rust, false,
            Ok(("fn g(v: u8) -> u8 {\n    ({ fn h(v: u8) -> u8 { v } h(v) })\n}\n", vec![2]))),
        ("nested fn scope", captured, vec![at(captured.find("f(").unwrap())], "f", nested, x, Rust, true,
            Ok(("fn g(v: u8) -> u8 {\n    ({ fn h(v: u8) -> u8 { v } h(v) })\n}\n", vec![2]))),
        ("not captured", safe, vec![at(8)], "f", nested, x, Rust, true,
            Ok(("let y = ({ fn h(v: u8) -> u8 { v } h(k) });\n", vec![1]))),
        ("argument k + v outside the nested fn", "let y = f(k + v);\n", vec![at(8)], "f", nested, x, Rust, true,
            Ok(("let y = ({ fn h(v: u8) -> u8 { v } h((k + v)) });\n", vec![1]))),
        ("argument obj.v is no capture", "let y = f(obj.v);\n", vec![at(8)], "f", nested, x, Rust, true,
            Ok(("let y = ({ fn h(v: u8) -> u8 { v } h(obj.v) });\n", vec![1]))),
        ("Python local", py_local, inc(py_local), "inc", "a + STEP", a, Python, true, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.py".into()), line: Some(4),
            reason: "the body of `inc` reads `STEP`, which the calling code may bind at b.py line 4".into(),
        })),
        ("block constant", block_const, inc(block_const), "inc", "a + STEP", a, Rust, true, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(1),
            reason: "the body of `inc` reads `STEP`, which the calling code may bind at b.rs line 1".into(),
        })),
        ("local", local, inc(local), "inc", "a + STEP", a, Rust, true, Err(InlineRefusal {
            kind: InlineRefusalKind::Refused, path: Some("b.rs".into()), line: Some(1),
            reason: "the body of `inc` reads `STEP`, which the calling code may bind at b.rs line 1".into(),
        })),
        ("constant", constant, inc(constant), "inc", "a + STEP", a, Rust, true,
            Ok(("const STEP: i32 = 1;\nfn g() { let n = (1 + STEP); }", vec![2]))),
        ("module assignment", module, inc(module), "inc", "a + STEP", a, Python, true,
            Ok(("STEP = 1\ndef g(y):\n    return (y + STEP)\n", vec![3]))),
    ] {
        let path = if language == Rust { "b.rs" } else { "b.py" };
        let file = InlineFile { path: path.into(), content: input.as_bytes().to_vec(), calls };
        let expected = expected.map(|(output, lines)| InlineRewrite {
            path: path.into(), content: output.as_bytes().to_vec(), lines_changed: lines,
            unverified: vec![], deleted_lines: None,
        });
        let body = InlineBody::Value(body.into());
        let request = InlineRequest { name: name.into(), ..InlineRequest::default() };
        assert_eq!(rewrite_inline_file(&file, &request, &body, params, language, definition, None), expected, "{label}");
    }
}
