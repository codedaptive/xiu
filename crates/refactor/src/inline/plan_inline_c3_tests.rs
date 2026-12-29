// codechi:test zut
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

macro_rules! positive_rows {
    ($( $test:ident: ($language:expr, $source:expr, $body:expr, $params:expr, $input:expr, $output:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let input = request($language, $source, $body, $params, $input);
                let before = input.clone();
                assert_eq!(plan_inline(&input), Ok(vec![InlineRewrite {
                    path: "a".into(), content: $output.as_bytes().to_vec(), lines_changed: vec![1],
                    unverified: vec![], deleted_lines: None,
                }]));
                assert_eq!(input, before);
            }
        )+
    };
}

positive_rows! {
    go_function: ("go", "func add(x int) int { return x + 1 }", "return x + 1",
        &[("x", "x int")], "result := add(2)\n", "result := (2 + 1)\n"),
    swift_function: ("swift", "func add(_ x: Int) -> Int { return x + 1 }", "return x + 1",
        &[("x", "_ x: Int")], "let result = add(2)\n", "let result = (2 + 1)\n"),
    typescript_function: ("typescript", "function add(x: number): number { return x + 1; }", "return x + 1;",
        &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
    tsx_function: ("tsx", "function add(x: number): number { return x + 1; }", "return x + 1;",
        &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
    go_written_receiver: ("go", "func (c Counter) add(x int) int { return c.value + x }", "return c.value + x",
        &[("c", "c Counter"), ("x", "x int")], "result := item.add(2)\n", "result := (item.value + 2)\n"),
    swift_implicit_receiver: ("swift", "func add(_ x: Int) -> Int { return self.value + x }", "return self.value + x",
        &[("self", ""), ("x", "_ x: Int")], "let result = item.add(2)\n", "let result = (item.value + 2)\n"),
    typescript_implicit_receiver: ("typescript", "add(x: number): number { return this.value + x; }", "return this.value + x;",
        &[("this", ""), ("x", "x: number")], "const result = item.add(2);\n", "const result = (item.value + 2);\n"),
    tsx_implicit_receiver: ("tsx", "add(x: number): number { return this.value + x; }", "return this.value + x;",
        &[("this", ""), ("x", "x: number")], "const result = item.add(2);\n", "const result = (item.value + 2);\n"),
    typescript_declared_generic: ("typescript", "function add<T>(x: number): number { return x + 1; }", "return x + 1;",
        &[("x", "x: number")], "const result = add(2);\n", "const result = (2 + 1);\n"),
    go_declared_generic: ("go", "func add[T any](x int) int { return x + 1 }", "return x + 1",
        &[("x", "x int")], "result := add(2)\n", "result := (2 + 1)\n"),
    typescript_private_declaration: ("typescript", "function add(x: number): number { return x + 1; }", "return x + 1;",
        &[("x", "x: number")], "const hidden = 7; const result = add(2);\n",
        "const hidden = 7; const result = (2 + 1);\n"),
    swift_await_outside_call: ("swift", "func add(_ x: Int) -> Int { return x + 1 }", "return x + 1",
        &[("x", "_ x: Int")], "let result = await add(2)\n", "let result = await (2 + 1)\n"),
    typescript_await_outside_call: ("typescript", "function add(x: number): number { return x + 1; }", "return x + 1;",
        &[("x", "x: number")], "const result = await add(2);\n", "const result = await (2 + 1);\n"),
    tsx_await_outside_call: ("tsx", "function add(x: number): number { return x + 1; }", "return x + 1;",
        &[("x", "x: number")], "const result = await add(2);\n", "const result = await (2 + 1);\n"),
}

fn assert_await_refusal(input: &InlineRequest, token: &str) {
    let refusal = plan_inline(input).unwrap_err();
    assert_eq!(refusal.kind, InlineRefusalKind::Refused);
    assert!(refusal.reason.contains(token), "{refusal:?}");
}

macro_rules! await_refusal_rows {
    ($( $test:ident: ($language:expr, $source:expr, $body:expr, $delete:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let mut input = request($language, $source, $body, &[], concat!("add()\n", $source, "\n"));
                input.delete = $delete.then_some(DefinitionLines { start_line: 2, end_line: 2 });
                assert_await_refusal(&input, "await");
            }
        )+
    };
}

await_refusal_rows! {
    await_swift: ("swift", "func add() async -> Int { return await fetch() }", "return await fetch()", false),
    await_swift_after_tokens_delete: ("swift", "func add() async -> Int { return 1 + (await fetch()) }", "return 1 + (await fetch())", true),
    await_typescript: ("typescript", "async function add() { return await fetch(); }", "return await fetch();", false),
    await_typescript_after_tokens_delete: ("typescript", "async function add() { return 1 + await fetch(); }", "return 1 + await fetch();", true),
    await_tsx: ("tsx", "async function add() { return await fetch(); }", "return await fetch();", false),
    await_tsx_after_tokens_delete: ("tsx", "async function add() { return 1 + await fetch(); }", "return 1 + await fetch();", true),
}

macro_rules! await_defer_rows {
    ($( $test:ident: ($language:expr, $source:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let mut input = request($language, $source, "", &[], concat!("add()\n", $source, "\n"));
                input.verdict = InlineVerdict::Refused { reason: RefusalReason::Defer };
                assert_await_refusal(&input, "defer");
            }
        )+
    };
}

await_defer_rows! {
    await_defer_swift: ("swift", "func add() async -> Int { return await fetch() }"),
    await_defer_typescript: ("typescript", "async function add() { return await fetch(); }"),
    await_defer_tsx: ("tsx", "async function add() { return await fetch(); }"),
}

fn refusal(language: &str, reason: RefusalReason, word: &str) {
    let mut input = request(language, "", "", &[], "before\r\nadd(2)\r\n");
    input.verdict = InlineVerdict::Refused { reason };
    let before = input.clone();
    assert_eq!(plan_inline(&input), Err(InlineRefusal {
        kind: InlineRefusalKind::Refused, path: Some("a".into()), line: None,
        reason: format!("Ting refuses to inline `add`: {word}"),
    }));
    assert_eq!(input, before);
}

macro_rules! refusal_cases {
    ($language:expr; $( $name:ident: $reason:expr => $word:expr ),+ $(,)?) => {
        $(#[test] fn $name() { refusal($language, $reason, $word); })+
    };
}

macro_rules! refusal_rows {
    ($( $module:ident: $language:expr ),+ $(,)?) => {
        $(
            mod $module {
                use super::{refusal, RefusalReason};
                refusal_cases! {
                    $language;
                    defer: RefusalReason::Defer => "defer",
                    spawn: RefusalReason::Spawn => "spawn",
                    captures: RefusalReason::Captures => "captures",
                    multi_return: RefusalReason::MultiReturn => "multi-return",
                    side_effect_arg: RefusalReason::SideEffectArg => "side-effect-arg",
                    not_single_statement: RefusalReason::NotSingleStatement => "not-single-statement",
                    inout: RefusalReason::Other("inout".into()) => "inout",
                    receiver: RefusalReason::Other("receiver".into()) => "receiver",
                    generic: RefusalReason::Other("generic".into()) => "generic",
                    private_name: RefusalReason::Other("private-name".into()) => "private-name",
                }
            }
        )+
    };
}

refusal_rows! {
    rust: "rust",
    python: "python",
    go: "go",
    swift: "swift",
    typescript: "typescript",
    tsx: "tsx",
}
