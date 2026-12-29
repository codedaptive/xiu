// codechi:test zut
use super::await_operator::await_operator;
use super::inline_language::InlineLanguage::{self, Swift, TypeScript};

fn check(rows: &[(InlineLanguage, &str, bool)]) {
    for &(language, body, expected) in rows {
        assert_eq!(await_operator(body, language, &mut Vec::new()), Some(expected), "{body}");
    }
}

#[test]
fn await_regex_literal_rows() {
    check(&[
        (TypeScript, r"/a\/await/", false),
        (TypeScript, r"/[/]await/", false),
        (TypeScript, r"/[\]/]await/g", false),
        (TypeScript, "!/'await/.test(x)", false),
        (TypeScript, "typeof /await/", false),
        (TypeScript, "x => /await/", false),
        (TypeScript, "f?.(/await/)", false),
        (Swift, "f(/await/)", false),
        (TypeScript, "a / await b", true),
        (TypeScript, "a! / await b / c", true),
        (TypeScript, "a++ / await b / c", true),
        (TypeScript, "f(a) / await b / c", true),
        (TypeScript, "a.return / await b / c", true),
        (TypeScript, "/x/ / await b", true),
        (TypeScript, "/x/.test(await b)", true),
        (Swift, "a.reduce(0, /) + await b / c", true),
    ]);
}

#[test]
fn await_method_name_rows() {
    check(&[
        (TypeScript, "({ async await(a = (1)) { return a; } })", false),
        (TypeScript, "({ a: 1, *await(): number { return 1; } })", false),
        (TypeScript, "({ await<T>(x: T) { return x; } })", false),
        (TypeScript, "({ await(x)\n{ return x; } })", false),
        (TypeScript, "f(); await (x)\n{ y; }", true),
        (TypeScript, "({ await() { return await x; } })", true),
        (TypeScript, "({ async run() { return await (x); } })", true),
        (TypeScript, "[y, await (x)]", true),
        (TypeScript, "c ? y * await (x) : z", true),
        (Swift, "run { await (x) { y } }", true),
    ]);
}

#[test]
fn await_enclosing_brace_rows() {
    check(&[
        (TypeScript, "if (a) { await (x)\n{ y; } }", true),
        (TypeScript, "f(); a: b: { g(); await (x)\n{ y } }", true),
        (TypeScript, "({ case: 1, b: { await(x) {} } })", false),
        (TypeScript, "if (a) { f(); } await (x)\n{ y; }", true),
        (TypeScript, "g(async () => { f(); await (x)\n{ y; } })", true),
        (TypeScript, "class A { static { f(); await (x)\n{ y; } } }", true),
        (TypeScript, "switch (a) { case 1: { f(); await (x)\n{ y; } } }", true),
        (TypeScript, "f(); outer: { g(); await (x)\n{ y; } }", true),
        (TypeScript, "class A { y = 1; await(x)\n{ return x; } }", false),
        (TypeScript, "class A extends mix({ a: 1 })<{ b: 2 }> { f() {} await(x)\n{ return x; } }", false),
        (TypeScript, "return { a() {}, await(x)\n{ return x; } };", false),
        (TypeScript, "const o = { a: { await(x)\n{ return x; } } };", false),
        (TypeScript, "interface I { a(): void; await(x): void; }", false),
        (TypeScript, "if (a) { outer: { f(); await (x)\n{ y } } }", true),
        (TypeScript, "outer: { f(); await (x)\n{ y } }", true),
        (TypeScript, "if (a) { outer: { inner: { f(); await (x)\n{ y } } } }", true),
        (TypeScript, "({ case: { await(x) {} } })", false),
        (TypeScript, "({ a: { case: { await(x) {} } } })", false),
    ]);
}
