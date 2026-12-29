// codechi:test zit
use super::super::{
    plan_inline, CallPlace, DefinitionLines, InlineFile, InlineRefusal, InlineRefusalKind, InlineRequest, InlineRewrite,
};
use ting::{InlineParam, InlineVerdict, RefusalReason};

fn request(language: &str, source: &str, body: &str, params: &[(&str, &str)], input: &str) -> InlineRequest {
    let start = input.find("add").unwrap();
    InlineRequest {
        name: "add".into(), language: language.into(), definition_path: "a".into(),
        definition_source: source.into(), delete: None,
        verdict: InlineVerdict::Inlinable {
            body: body.into(),
            params: params.iter().map(|(name, text)| InlineParam {
                name: Some((*name).into()), text: (*text).into(),
            }).collect(),
        },
        files: vec![InlineFile {
            path: "a".into(), content: input.as_bytes().to_vec(),
            calls: vec![CallPlace { start_byte: start, end_byte: start + 3, verified: true, side_effects: false }],
        }],
    }
}

const GO: &[&str] = &["go"];
const SWIFT: &[&str] = &["swift"];
const TYPESCRIPT: &[&str] = &["typescript", "tsx"];

type PositiveRow = (
    &'static str, &'static [&'static str], &'static str, &'static str,
    &'static [(&'static str, &'static str)], &'static str, &'static str,
);

#[test]
fn positive_rows() {
    const CASES: &[PositiveRow] = &[
        ("function", GO, "func add(x int) int { return x + 1 }", "return x + 1",
            &[("x", "x int")], "result := add(2)\n", "result := (2 + 1)\n"),
        ("function", SWIFT, "func add(_ x: Int) -> Int { return x + 1 }", "return x + 1",
            &[("x", "_ x: Int")], "let result = add(2)\n", "let result = (2 + 1)\n"),
        ("function", TYPESCRIPT, "function add(x: number): number { return x + 1; }", "return x + 1;",
            &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
        ("written receiver", GO, "func (c Counter) add(x int) int { return c.value + x }", "return c.value + x",
            &[("c", "c Counter"), ("x", "x int")], "result := item.add(2)\n", "result := (item.value + 2)\n"),
        ("implicit receiver", SWIFT, "func add(_ x: Int) -> Int { return self.value + x }",
            "return self.value + x", &[("self", ""), ("x", "_ x: Int")],
            "let result = item.add(2)\n", "let result = (item.value + 2)\n"),
        ("implicit receiver", TYPESCRIPT, "add(x: number): number { return this.value + x; }",
            "return this.value + x;", &[("this", ""), ("x", "x: number")],
            "const result = item.add(2);\n", "const result = (item.value + 2);\n"),
        ("declared generic", TYPESCRIPT, "function add<T>(x: number): number { return x + 1; }",
            "return x + 1;", &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
        ("declared generic", GO, "func add[T any](x int) int { return x + 1 }", "return x + 1",
            &[("x", "x int")], "result := add(2)\n", "result := (2 + 1)\n"),
        ("private declaration", TYPESCRIPT, "function add(x: number): number { return x + 1; }",
            "return x + 1;", &[("x", "x: number")], "const hidden = 7; const result = add(2);\n",
            "const hidden = 7; const result = (2 + 1);\n"),
        ("await outside call", SWIFT, "func add(_ x: Int) -> Int { return x + 1 }", "return x + 1",
            &[("x", "_ x: Int")], "let result = await add(2)\n", "let result = await (2 + 1)\n"),
        ("await outside call", TYPESCRIPT, "function add(x: number): number { return x + 1; }",
            "return x + 1;", &[("x", "x: number")], "const result = await add(2);\n",
            "const result = await (2 + 1);\n"),
        ("escaped literal", SWIFT, r#"func add() -> String { return "\\(await fetch())" }"#,
            r#"return "\\(await fetch())""#, &[], "let result = add()\n", "let result = \"\\\\(await fetch())\"\n"),
        ("escaped literal", TYPESCRIPT, r"function add() { return `\${await fetch()}`; }",
            r"return `\${await fetch()}`;", &[], "const result = add();\n", "const result = `\\${await fetch()}`;\n"),
    ];
    for &(label, languages, source, body, params, input, output) in CASES {
        for &language in languages {
            let input = request(language, source, body, params, input);
            assert_eq!(plan_inline(&input), Ok(vec![InlineRewrite {
                path: "a".into(), content: output.as_bytes().to_vec(), lines_changed: vec![1],
                unverified: vec![], deleted_lines: None,
            }]), "{language} {label}");
        }
    }
}

fn assert_refusal(label: &str, input: &InlineRequest, reason: &str) {
    assert_eq!(plan_inline(input), Err(InlineRefusal {
        kind: InlineRefusalKind::Refused, path: Some("a".into()), line: None,
        reason: reason.into(),
    }), "{} {label}", input.language);
}

#[test]
fn await_refusal_rows() {
    const AWAIT: &str = "the body of `add` uses `await`, whose value depends on where it is written";
    const DEFER: &str = "Ting refuses to inline `add`: defer";
    for (label, languages, source, body, delete, reason) in [
        ("await", SWIFT, "func add() async -> Int { return await fetch() }",
            Some("return await fetch()"), false, AWAIT),
        ("after tokens, delete", SWIFT, "func add() async -> Int { return 1 + (await fetch()) }",
            Some("return 1 + (await fetch())"), true, AWAIT),
        ("await", TYPESCRIPT, "async function add() { return await fetch(); }",
            Some("return await fetch();"), false, AWAIT),
        ("after tokens, delete", TYPESCRIPT, "async function add() { return 1 + await fetch(); }",
            Some("return 1 + await fetch();"), true, AWAIT),
        ("after division", TYPESCRIPT, "async function add() { return a / await b; }",
            Some("return a / await b;"), false, AWAIT),
        ("raw interpolation, delete", SWIFT, r##"func add() async -> String { return #"\#(await fetch())"# }"##,
            Some(r##"return #"\#(await fetch())"#"##), true, AWAIT),
        ("raw two hashes", SWIFT, r###"func add() async -> String { return ##"\##(await fetch())"## }"###,
            Some(r###"return ##"\##(await fetch())"##"###), false, AWAIT),
        ("ordinary interpolation", SWIFT, r#"func add() async -> String { return "\(await fetch())" }"#,
            Some(r#"return "\(await fetch())""#), false, AWAIT),
        ("interpolation, delete", TYPESCRIPT, "async function add() { return `${await fetch()}`; }",
            Some("return `${await fetch()}`;"), true, AWAIT),
        ("interpolation division", TYPESCRIPT, "async function add() { return `${a / await b}`; }",
            Some("return `${a / await b}`;"), false, AWAIT),
        ("interpolation regex delimiter", TYPESCRIPT,
            "async function add() { return `${/[}]/.test(x) ? await fetch() : 0}`; }",
            Some("return `${/[}]/.test(x) ? await fetch() : 0}`;"), false, AWAIT),
        ("deferred", SWIFT, "func add() async -> Int { return await fetch() }", None, false, DEFER),
        ("deferred", TYPESCRIPT, "async function add() { return await fetch(); }", None, false, DEFER),
        ("interpolation deferred", SWIFT, r##"func add() async -> String { return #"\#(await fetch())"# }"##,
            None, false, DEFER),
        ("interpolation deferred", TYPESCRIPT, "async function add() { return `${await fetch()}`; }",
            None, false, DEFER),
    ] {
        for &language in languages {
            let mut input = request(language, source, body.unwrap_or(""), &[], &format!("add()\n{source}\n"));
            if body.is_none() {
                input.verdict = InlineVerdict::Refused { reason: RefusalReason::Defer };
            }
            input.delete = delete.then_some(DefinitionLines { start_line: 2, end_line: 2 });
            assert_refusal(label, &input, reason);
        }
    }
}

#[test]
fn interpolation_refusal_rows() {
    const RAW: &str = "the body of `add` cannot be read safely: a raw string";
    const FORMAT: &str = "the body of `add` cannot be read safely: a format string";
    for (label, languages, source, body, reason) in [
        ("raw literal", SWIFT, r##"func add() -> String { return #"await fetch()"# }"##,
            r##"return #"await fetch()"#"##, RAW),
        ("raw mismatched hash", SWIFT, r###"func add() -> String { return ##"\#(await fetch())"## }"###,
            r###"return ##"\#(await fetch())"##"###, RAW),
        ("raw member", SWIFT, r##"func add() -> String { return #"\#(value.await)"# }"##,
            r##"return #"\#(value.await)"#"##, RAW),
        ("ordinary member", SWIFT, r#"func add() -> String { return "\(value.await)" }"#,
            r#"return "\(value.await)""#, FORMAT),
        ("member", TYPESCRIPT, "function add() { return `${value.await}`; }",
            "return `${value.await}`;", FORMAT),
    ] {
        for &language in languages {
            let input = request(language, source, body, &[], "let result = add()\n");
            assert_refusal(label, &input, reason);
        }
    }
}

#[test]
fn verdict_refusal_rows() {
    for language in ["rust", "python", "go", "swift", "typescript", "tsx"] {
        for (reason, word) in [
            (RefusalReason::Defer, "defer"),
            (RefusalReason::Spawn, "spawn"),
            (RefusalReason::Captures, "captures"),
            (RefusalReason::MultiReturn, "multi-return"),
            (RefusalReason::SideEffectArg, "side-effect-arg"),
            (RefusalReason::NotSingleStatement, "not-single-statement"),
            (RefusalReason::Other("inout".into()), "inout"),
            (RefusalReason::Other("receiver".into()), "receiver"),
            (RefusalReason::Other("generic".into()), "generic"),
            (RefusalReason::Other("private-name".into()), "private-name"),
        ] {
            let mut input = request(language, "", "", &[], "before\r\nadd(2)\r\n");
            input.verdict = InlineVerdict::Refused { reason };
            assert_refusal(word, &input, &format!("Ting refuses to inline `add`: {word}"));
        }
    }
}
