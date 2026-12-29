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
        (TypeScript, "({ await() { return await x; } })", true),
        (TypeScript, "({ async run() { return await (x); } })", true),
        (TypeScript, "[y, await (x)]", true),
        (TypeScript, "c ? y * await (x) : z", true),
        (Swift, "run { await (x) { y } }", true),
    ]);
}
