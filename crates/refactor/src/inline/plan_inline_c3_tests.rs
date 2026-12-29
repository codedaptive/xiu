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

type PositiveRow = (
    &'static str, &'static str, &'static str, &'static str,
    &'static [(&'static str, &'static str)], &'static str, &'static str,
);

#[test]
fn positive_rows() {
    let cases: [PositiveRow; 14] = [
        ("go function", "go", "func add(x int) int { return x + 1 }", "return x + 1",
            &[("x", "x int")], "result := add(2)\n", "result := (2 + 1)\n"),
        ("swift function", "swift", "func add(_ x: Int) -> Int { return x + 1 }", "return x + 1",
            &[("x", "_ x: Int")], "let result = add(2)\n", "let result = (2 + 1)\n"),
        ("typescript function", "typescript", "function add(x: number): number { return x + 1; }", "return x + 1;",
            &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
        ("tsx function", "tsx", "function add(x: number): number { return x + 1; }", "return x + 1;",
            &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
        ("go written receiver", "go", "func (c Counter) add(x int) int { return c.value + x }", "return c.value + x",
            &[("c", "c Counter"), ("x", "x int")], "result := item.add(2)\n", "result := (item.value + 2)\n"),
        ("swift implicit receiver", "swift", "func add(_ x: Int) -> Int { return self.value + x }",
            "return self.value + x", &[("self", ""), ("x", "_ x: Int")],
            "let result = item.add(2)\n", "let result = (item.value + 2)\n"),
        ("typescript implicit receiver", "typescript", "add(x: number): number { return this.value + x; }",
            "return this.value + x;", &[("this", ""), ("x", "x: number")],
            "const result = item.add(2);\n", "const result = (item.value + 2);\n"),
        ("tsx implicit receiver", "tsx", "add(x: number): number { return this.value + x; }",
            "return this.value + x;", &[("this", ""), ("x", "x: number")],
            "const result = item.add(2);\n", "const result = (item.value + 2);\n"),
        ("typescript declared generic", "typescript", "function add<T>(x: number): number { return x + 1; }",
            "return x + 1;", &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
        ("go declared generic", "go", "func add[T any](x int) int { return x + 1 }", "return x + 1",
            &[("x", "x int")], "result := add(2)\n", "result := (2 + 1)\n"),
        ("typescript private declaration", "typescript", "function add(x: number): number { return x + 1; }",
            "return x + 1;", &[("x", "x: number")], "const hidden = 7; const result = add(2);\n",
            "const hidden = 7; const result = (2 + 1);\n"),
        ("swift await outside call", "swift", "func add(_ x: Int) -> Int { return x + 1 }", "return x + 1",
            &[("x", "_ x: Int")], "let result = await add(2)\n", "let result = await (2 + 1)\n"),
        ("typescript await outside call", "typescript", "function add(x: number): number { return x + 1; }",
            "return x + 1;", &[("x", "x: number")], "const result = await add(2);\n",
            "const result = await (2 + 1);\n"),
        ("tsx await outside call", "tsx", "function add(x: number): number { return x + 1; }", "return x + 1;",
            &[("x", "x: number")], "const result = await add(2);\n", "const result = await (2 + 1);\n"),
    ];
    let no_params: &[(&str, &str)] = &[];
    for (label, language, source, body, params, input, output) in cases.into_iter().chain([
        ("swift escaped literal", "swift", r#"func add() -> String { return "\\(await fetch())" }"#,
            r#"return "\\(await fetch())""#, no_params, "let result = add()\n", "let result = \"\\\\(await fetch())\"\n"),
        ("typescript escaped literal", "typescript", r"function add() { return `\${await fetch()}`; }",
            r"return `\${await fetch()}`;", no_params, "const result = add();\n", "const result = `\\${await fetch()}`;\n"),
        ("tsx escaped literal", "tsx", r"function add() { return `\${await fetch()}`; }",
            r"return `\${await fetch()}`;", no_params, "const result = add();\n", "const result = `\\${await fetch()}`;\n"),
    ]) {
        let input = request(language, source, body, params, input);
        assert_eq!(plan_inline(&input), Ok(vec![InlineRewrite {
            path: "a".into(), content: output.as_bytes().to_vec(), lines_changed: vec![1],
            unverified: vec![], deleted_lines: None,
        }]), "{label}");
    }
}

fn assert_refusal(label: &str, input: &InlineRequest, reason: &str) {
    assert_eq!(plan_inline(input), Err(InlineRefusal {
        kind: InlineRefusalKind::Refused, path: Some("a".into()), line: None,
        reason: reason.into(),
    }), "{label}");
}

#[test]
fn await_refusal_rows() {
    const AWAIT: &str = "the body of `add` uses `await`, whose value depends on where it is written";
    const DEFER: &str = "Ting refuses to inline `add`: defer";
    for (label, language, source, body, delete, reason) in [
        ("swift", "swift", "func add() async -> Int { return await fetch() }",
            Some("return await fetch()"), false, AWAIT),
        ("swift after tokens, delete", "swift", "func add() async -> Int { return 1 + (await fetch()) }",
            Some("return 1 + (await fetch())"), true, AWAIT),
        ("typescript", "typescript", "async function add() { return await fetch(); }",
            Some("return await fetch();"), false, AWAIT),
        ("typescript after tokens, delete", "typescript", "async function add() { return 1 + await fetch(); }",
            Some("return 1 + await fetch();"), true, AWAIT),
        ("typescript after division", "typescript", "async function add() { return a / await b; }",
            Some("return a / await b;"), false, AWAIT),
        ("tsx", "tsx", "async function add() { return await fetch(); }",
            Some("return await fetch();"), false, AWAIT),
        ("tsx after tokens, delete", "tsx", "async function add() { return 1 + await fetch(); }",
            Some("return 1 + await fetch();"), true, AWAIT),
        ("swift raw interpolation, delete", "swift", r##"func add() async -> String { return #"\#(await fetch())"# }"##,
            Some(r##"return #"\#(await fetch())"#"##), true, AWAIT),
        ("swift raw two hashes", "swift", r###"func add() async -> String { return ##"\##(await fetch())"## }"###,
            Some(r###"return ##"\##(await fetch())"##"###), false, AWAIT),
        ("swift ordinary interpolation", "swift", r#"func add() async -> String { return "\(await fetch())" }"#,
            Some(r#"return "\(await fetch())""#), false, AWAIT),
        ("typescript interpolation, delete", "typescript", "async function add() { return `${await fetch()}`; }",
            Some("return `${await fetch()}`;"), true, AWAIT),
        ("tsx interpolation, delete", "tsx", "async function add() { return `${await fetch()}`; }",
            Some("return `${await fetch()}`;"), true, AWAIT),
        ("swift deferred", "swift", "func add() async -> Int { return await fetch() }", None, false, DEFER),
        ("typescript deferred", "typescript", "async function add() { return await fetch(); }", None, false, DEFER),
        ("tsx deferred", "tsx", "async function add() { return await fetch(); }", None, false, DEFER),
        ("swift interpolation deferred", "swift", r##"func add() async -> String { return #"\#(await fetch())"# }"##,
            None, false, DEFER),
        ("typescript interpolation deferred", "typescript", "async function add() { return `${await fetch()}`; }",
            None, false, DEFER),
        ("tsx interpolation deferred", "tsx", "async function add() { return `${await fetch()}`; }", None, false, DEFER),
    ] {
        let mut input = request(language, source, body.unwrap_or(""), &[], &format!("add()\n{source}\n"));
        if body.is_none() {
            input.verdict = InlineVerdict::Refused { reason: RefusalReason::Defer };
        }
        input.delete = delete.then_some(DefinitionLines { start_line: 2, end_line: 2 });
        assert_refusal(label, &input, reason);
    }
}

#[test]
fn interpolation_refusal_rows() {
    const RAW: &str = "the body of `add` cannot be read safely: a raw string";
    const FORMAT: &str = "the body of `add` cannot be read safely: a format string";
    for (label, language, source, body, reason) in [
        ("swift raw literal", "swift", r##"func add() -> String { return #"await fetch()"# }"##,
            r##"return #"await fetch()"#"##, RAW),
        ("swift raw mismatched hash", "swift", r###"func add() -> String { return ##"\#(await fetch())"## }"###,
            r###"return ##"\#(await fetch())"##"###, RAW),
        ("swift raw member", "swift", r##"func add() -> String { return #"\#(value.await)"# }"##,
            r##"return #"\#(value.await)"#"##, RAW),
        ("swift ordinary member", "swift", r#"func add() -> String { return "\(value.await)" }"#,
            r#"return "\(value.await)""#, FORMAT),
        ("typescript member", "typescript", "function add() { return `${value.await}`; }",
            "return `${value.await}`;", FORMAT),
        ("tsx member", "tsx", "function add() { return `${value.await}`; }",
            "return `${value.await}`;", FORMAT),
    ] {
        let input = request(language, source, body, &[], "let result = add()\n");
        assert_refusal(label, &input, reason);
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
            assert_refusal(language, &input, &format!("Ting refuses to inline `add`: {word}"));
        }
    }
}
