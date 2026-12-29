// codechi:test zit
use super::inline_language::InlineLanguage::{Go, Python, Rust, Swift, TypeScript};
use super::place_dependent_name::place_dependent_name;
use ting::InlineParam;

#[test]
fn place_dependent_name_rows() {
    let rows = [
        (Rust, "line!()", Some("line!")),
        (Rust, "column!()", Some("column!")),
        (Rust, "file !()", Some("file!")),
        (Rust, "module_path!()", Some("module_path!")),
        (Rust, "include!(\"src.rs\")", Some("include!")),
        (Rust, "include_str!(\"text\")", Some("include_str!")),
        (Rust, "include_bytes!(\"data\")", Some("include_bytes!")),
        (Rust, "std::line!()", Some("line!")),
        (Rust, "panic!()", Some("panic!")),
        (Rust, "assert!(x)", Some("assert!")),
        (Rust, "assert_eq!(x, y)", Some("assert_eq!")),
        (Rust, "assert_ne!(x, y)", Some("assert_ne!")),
        (Rust, "debug_assert!(x)", Some("debug_assert!")),
        (Rust, "debug_assert_eq!(x, y)", Some("debug_assert_eq!")),
        (Rust, "debug_assert_ne!(x, y)", Some("debug_assert_ne!")),
        (Rust, "todo!()", Some("todo!")),
        (Rust, "unimplemented!()", Some("unimplemented!")),
        (Rust, "unreachable!()", Some("unreachable!")),
        (Rust, "dbg!(x)", Some("dbg!")),
        (Rust, "Location::caller()", Some("Location::caller")),
        (Rust, "std::panic::Location::caller()", Some("Location::caller")),
        (Rust, "Location :: caller()", Some("Location::caller")),
        (Rust, "x.await", Some("await")),
        (Python, "await x", Some("await")),
        (Rust, "awaited", None),
        (Python, "awaited", None),
        (Rust, "my_panic!()", None),
        (Rust, "MyLocation::caller()", None),
        (Rust, "Location::callers()", None),
        (Rust, "\"panic!()\"", None),
        (Rust, "assert_x!()", None),
        (Rust, "line != 0", None),
        (Rust, "\"line!()\"", None),
        (Rust, "format!(\"{}\", x)", None),
        (Python, "dir()", Some("dir")),
        (Python, "dir(x)", Some("dir")),
        (Python, "(lambda dir: dir)(1)", None),
        (Python, "[vars for vars in xs]", None),
        (Python, "eval(code)", Some("eval")),
        (Python, "exec(code)", Some("exec")),
        (Python, "globals()", Some("globals")),
        (Python, "locals()", Some("locals")),
        (Python, "super()", Some("super")),
        (Python, "vars", Some("vars")),
        (Python, "x.locals", None),
        (Python, "\"globals\"", None),
        (Python, "x.locals + vars() + dir()", Some("vars")),
        (Python, "dict(vars=a)", None),
        (Python, "vars == x", Some("vars")),
        (Go, "v.await", None),
        (Go, "value + await", None),
        (Swift, "self.value", None),
        (Swift, "await value", Some("await")),
        (Swift, "value + await fetch()", Some("await")),
        (Swift, "value.await + awaited", None),
        (Swift, "value /* await fetch() */ + other", None),
        (Swift, "\"await fetch()\"", None),
        (TypeScript, "await value", Some("await")),
        (TypeScript, "value + await fetch()", Some("await")),
        (TypeScript, "this.await", None),
        (TypeScript, "value.await + awaited", None),
        (TypeScript, "value /* await fetch() */ + other", None),
        (TypeScript, "\"await fetch()\"", None),
        (TypeScript, "({ await: value })", None),
    ];
    for (language, body, expected) in rows {
        let forms = super::body_forms::body_forms(body, language).unwrap();
        assert_eq!(place_dependent_name(body, &[], &forms, language).as_deref(), expected, "{body}");
    }
    let params = [InlineParam { name: Some("dir".into()), text: "dir".into() }];
    for (body, expected) in [("dir", None), ("dir + locals()", Some("locals"))] {
        let forms = super::body_forms::body_forms(body, Python).unwrap();
        assert_eq!(place_dependent_name(body, &params, &forms, Python).as_deref(), expected, "{body}");
    }
}
