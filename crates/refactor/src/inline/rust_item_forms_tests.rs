// codechi:test zut
use super::form::Form;
use super::rust_item_forms::rust_item_forms;
use super::tokenize::tokenize;
use super::inline_language::InlineLanguage;

#[test]
fn rust_item_forms_rows() {
    type Row<'a> = (&'a str, &'a str, &'a [(&'a [&'a str], &'a str)]);
    let rows: &[Row] = &[
        ("Outside a block no item binds", "struct S;", &[]),
        ("Ordinary expressions introduce no items", "{ f(x) }", &[]),
        ("Function pointer is not a declaration", "{ let f: fn(i32) = g; }", &[]),
        ("Nested item restores the outer scope", "{ { struct S; } type T = S; }", &[
            (&["S"], "{ struct S; }"), (&["T"], "{ { struct S; } type T = S; }"),
        ]),
        ("Grouped imports keep aliases and globs", "{ use a::{b, c as _d, e::*}; }", &[
            (&["b", "_d", "*"], "{ use a::{b, c as _d, e::*}; }"),
        ]),
        ("Parenthesized macro tokens are not block items", "{ m!(struct S;); }", &[]),
        ("Parameters stay within the function", "{ f(1); fn f(x: u8) -> u8 { x } }", &[
            (&["x"], "fn f(x: u8) -> u8 { x }"), (&["f"], "{ f(1); fn f(x: u8) -> u8 { x } }"),
        ]),
        ("Generics exclude bound arguments and signature items",
            "{ fn f<'a, T: A<B, C>, const N: usize>(x: T) {} }", &[
                (&["a", "T", "N", "x"], "fn f<'a, T: A<B, C>, const N: usize>(x: T) {}"),
                (&["f"], "{ fn f<'a, T: A<B, C>, const N: usize>(x: T) {} }"),
            ]),
        ("Bound parentheses are not parameters", "{ fn f<T: Fn(A, B)>(g: T) {} }", &[
            (&["T", "g"], "fn f<T: Fn(A, B)>(g: T) {}"), (&["f"], "{ fn f<T: Fn(A, B)>(g: T) {} }"),
        ]),
        ("Bodyless declaration binds only its name", "{ fn f(x: T); }", &[
            (&["f"], "{ fn f(x: T); }"),
        ]),
        ("Missing parameter list creates no function scope", "{ fn f }", &[(&["f"], "{ fn f }")]),
    ];
    for &(label, text, bindings) in rows {
        let (tokens, spans) = tokenize(text, InlineLanguage::Rust).unwrap();
        let mut forms = Vec::new();
        rust_item_forms(&tokens, &spans, &mut forms).unwrap_or_else(|e| panic!("{label}: {e}"));
        let expected: Vec<_> = bindings.iter().map(|&(names, needle)| {
            let start = text.find(needle).unwrap();
            Form {
                names: names.iter().map(|&name| name.into()).collect(),
                scopes: vec![start..start + needle.len(); 1],
                call_site: false,
            }
        }).collect();
        assert_eq!(forms, expected, "{label}");
    }
    for (label, text) in [
        ("Unclosed item block is refused", "{ struct S;"),
        ("Unclosed function body is refused", "{ fn f() {"),
        ("Unreadable parameter propagates refusal", "{ fn f(MAX: T) {} }"),
    ] {
        let (tokens, spans) = tokenize(text, InlineLanguage::Rust).unwrap();
        assert_eq!(rust_item_forms(&tokens, &spans, &mut vec![]),
            Err("a pattern name refactor cannot read".into()), "{label}");
    }
}
