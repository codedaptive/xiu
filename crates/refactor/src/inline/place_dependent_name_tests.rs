// codechi:test zit
use super::language::Language::{Python, Rust};
use super::place_dependent_name::place_dependent_name;
use super::InlineParam;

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
    ];
    for (language, body, expected) in rows {
        assert_eq!(place_dependent_name(body, &[], language).as_deref(), expected, "{body}");
    }
    let params = [InlineParam { name: Some("dir".into()), text: "dir".into() }];
    for (body, expected) in [("dir", None), ("dir + locals()", Some("locals"))] {
        assert_eq!(place_dependent_name(body, &params, Python).as_deref(), expected, "{body}");
    }
}
