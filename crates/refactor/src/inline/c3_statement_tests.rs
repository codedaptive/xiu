// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Swift, TypeScript};
use super::source_statement_tests::assert_statement_rows;

#[test]
fn c3_statement_rows() {
    assert_statement_rows(&[
        (Go, "func add(x int) int { return x + 1 }", Ok(false)),
        (Go, "func add[T any](x int) int { return x + 1 }", Ok(false)),
        (Go, "func show(x int) { touch(x) }", Ok(true)),
        (Go, "func show(x int) { }", Err("an empty body")),
        (Swift, "func add(_ x: Int) -> Int { x + 1 }", Ok(false)),
        (Swift, "func show(_ x: Int) { touch(x) }", Ok(true)),
        (Swift, "func show(_ x: Int) -> Void { touch(x) }", Ok(true)),
        (Swift, "func show(_ x: Int) -> () { touch(x) }", Ok(true)),
        (Swift, "func show(_ f: () -> Int) { f() }", Ok(true)),
        (Swift, "@MainActor func f() { g() }", Err("a decorated definition")),
        (TypeScript, "function add(x: number): number { return x + 1; }", Ok(false)),
        (TypeScript, "function f(): { a: number } { return g(); }", Ok(false)),
        (TypeScript, "show(x: number): void { this.log(x); }", Ok(true)),
        (TypeScript, "/**\n * doc\n */\n@log\nadd() { return 1; }", Err("a decorated definition")),
        (TypeScript, "const f = (x: number) => x", Err("a definition whose body cannot be read")),
    ]);
}
