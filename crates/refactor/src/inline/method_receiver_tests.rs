// codechi:test zut
use super::inline_language::InlineLanguage::{Go, Swift, TypeScript};
use super::method_receiver::method_receiver;
use super::InlineRequest;
use ting::InlineParam;

#[test]
fn method_receiver_rows() {
    for (language, source, first, text, dotted, valid) in [
        (Go, "func (c *Counter) f() int { return c.n }", "c", "c *Counter", true, true),
        (Go, "func (c Counter) f() int { return c.n }", "c", "c Counter", false, false),
        (Go, "func (c Counter) f() int { return c.n }", "c", "", true, false),
        (Go, "func (c Counter) f() int { return c.n }", "d", "c Counter", true, false),
        (Go, "func f(c Counter) int { return c.n }", "c", "c Counter", true, false),
        (Go, "func f(c Counter) int { return c.n }", "c", "c Counter", false, true),
        (Swift, "func f() -> Int { self.n }", "self", "", true, true),
        (Swift, "func f() -> Int { self.n }", "self", "", false, false),
        (Swift, "func f(_ n: Int) -> Int { n }", "n", "", true, false),
        (Swift, "func f(_ n: Int) -> Int { n }", "self", "", true, false),
        (TypeScript, "public f() { return this.n; }", "this", "", true, true),
        (TypeScript, "f(this: Counter) { return this.n; }", "this", "this: Counter", true, true),
        (TypeScript, "f(this: Counter) { return this.n; }", "this", "", true, false),
        (TypeScript, "function f() { return 1; }", "this", "", true, false),
        (TypeScript, "f() { return this.n; }", "this", "", false, false),
    ] {
        let request = InlineRequest {
            name: "f".into(), definition_source: source.into(), ..InlineRequest::default()
        };
        let params = [InlineParam { name: Some(first.into()), text: text.into() }];
        assert_eq!(method_receiver(&request, &params, language, dotted).is_ok(), valid, "{source}, {dotted}");
    }
}
