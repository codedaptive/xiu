// codechi:test zit
use super::body_error::BodyError;
use super::decorated::DECORATED;
use super::inline_language::InlineLanguage::{self, Go, Python, Rust, Swift, TypeScript};
use super::source_statement::source_statement;

#[test]
fn source_statement_rows() {
    let unreadable = Err("a definition whose body cannot be read");
    assert_statement_rows(&[
        (Rust, "fn f(x: i32) -> i32 { x + 1 }", Ok(false)),
        (Rust, "#[inline]\nfn f(x: i32) -> i32 { x + 1 }", Err("a decorated definition")),
        (Rust, "#[inline] fn f() { x }", Err("a decorated definition")),
        (Rust, "/// doc\nfn f(x: i32) -> i32 { return x + 1; }", Ok(false)),
        (Rust, "/// doc\n#[inline]\nfn f(x: i32) -> i32 { x + 1 }", Err("a decorated definition")),
        (Rust, "fn f() { return x + 1; }", Ok(false)),
        (Rust, "fn f() { return x + 1 }", Ok(false)),
        (Rust, "fn f() { x + 1; }", Ok(true)),
        (Rust, "fn f(x: i32) { touch(x); }", Ok(true)),
        (Rust, "fn f();", unreadable),
        (Rust, "fn f() { { x }", unreadable),
        (Rust, "fn f() { (x] }", unreadable),
        (Rust, "fn f() { /* }", unreadable),
        (Rust, "fn f() { /* /* inner */ } */ x; }", Ok(true)),
        (Rust, "fn f() { \"open }", unreadable),
        (Rust, "/// doc\n/* a /* b */ c */ #[inline]\nfn f() { x }", Err("a decorated definition")),
        (Rust, "fn f() { }", Err("an empty body")),
        (Rust, "fn f() { \"return\"; }", Ok(true)),
        (Rust, "fn f() { // return }\n x + 1 }", Ok(false)),
        (Rust, "fn f() { /* return */ x; /* } */ }", Ok(true)),
        (Rust, "fn f<'a>(x: &'a str) { return x; }", Ok(false)),
        (Rust, "fn f<T>() -> T where T: Default { T::default() }", Ok(false)),
        (Python, "def bump(x): return x + 1", Ok(false)),
        (Python, "def bump(x): return x + 1;", Ok(false)),
        (Python, "def bump(x): return x + 1;\n", Ok(false)),
        (Python, "def f(x): return x;;", Err("more than one statement")),
        (Python, "def f(x): ;", Err("an empty body")),
        (Python, "def f(x):", Err("an empty body")),
        (Python, "def f(x): return x + \\\n    1", Ok(false)),
        (Python, "def f(x): x + \\\r\n    1", Ok(true)),
        (Python, "def f(x): x + 1", Ok(true)),
        (Python, "def f(x): print(x)", Ok(true)),
        (Python, "def f(x): f(key = x)", Ok(true)),
        (Python, "def f(x): f(k==x)", Ok(true)),
        (Python, "def f(x): f(\nx\n)", Ok(true)),
        (Python, "def f(): passage()", Ok(true)),
        (Python, "def bump(x):\n    return x + 1", Ok(false)),
        (Python, "def f():\n    '''doc'''\n    return 1", Err("more than one statement")),
        (Python, "@decorator\ndef f(x): return x + 1", Err("a decorated definition")),
        (Python, "    @decorator\n    def m(self): return 1", Err("a decorated definition")),
        (Python, "async def f(): return 1", unreadable),
        (Python, "def f(x: int)", unreadable),
        (Python, "def f(x: dict[str, int] = {}) -> int: return 1", Ok(false)),
        (Python, "def f(x): return 'a:b'", Ok(false)),
        (Python, "def f(): \"return\"", Ok(true)),
        (Python, "def f(x): returning(x)", Ok(true)),
        (Python, "def f(x): return x; g()", Err("more than one statement")),
        (Python, "def m(self):\n        return 1", Ok(false)),
        (Python, "def f():\n    # return\n\n    f() # ;", Ok(true)),
        (Python, "def f(): # return", Err("an empty body")),
        (Rust, "/* c */ #[inline] fn f() { x }", Err("a decorated definition")),
        (Go, "func add[T any](x int) int { return x + 1 }", Ok(false)),
        (Swift, "func show(_ f: () -> Int) { f() }", Ok(true)),
        (Swift, "@MainActor func f() { g() }", Err("a decorated definition")),
        (TypeScript, "function f(): { a: number } { return g(); }", Ok(false)),
        (TypeScript, "/**\n * doc\n */\n@log\nadd() { return 1; }", Err("a decorated definition")),
        (TypeScript, "const f = (x: number) => x", Err("a definition whose body cannot be read")),
    ]);
}

fn assert_statement_rows(rows: &[(InlineLanguage, &str, Result<bool, &str>)]) {
    for &(language, source, expected) in rows {
        assert_eq!(
            source_statement(source, language).map_err(|e| match e {
                BodyError::Decorated => DECORATED.into(),
                BodyError::Unreadable(text) => text,
            }),
            expected.map_err(String::from),
            "{language:?} {source}"
        );
    }
}
