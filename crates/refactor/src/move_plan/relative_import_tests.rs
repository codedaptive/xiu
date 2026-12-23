// codechi:test zut
use super::relative_import;
use ting::ImportLine;

#[test]
fn relative_import_rows() {
    for (text, expected) in [
        ("fn f() {use crate::a::x;}", false),
        ("fn f() {use super::x;}", true),
        ("use super::a::x;", true),
        ("    use self::a::x;", true),
        ("use ::a::x;", true),
        ("pub use super::x;", true),
        ("use crate::myself::x;", false),
        ("use crate::a::x;", false),
        ("from . import x", true),
        ("    from .m import x", true),
        ("from m import x", false),
        ("use {super::a::x};", true),
        ("use {\n    self::a,\n};", true),
        ("use {::a::x};", true),
        ("use\tsuper::a;", true),
        ("use crate::a::{self, b};", false),
        ("from.x import a", true),
        ("from.import a", true),
        ("use{super::a::x};", true),
        ("pub(crate)use{self::a};", true),
        ("use crate::a; use super::b;", true),
        ("use crate::a; use self::b;", true),
        ("use crate::a::b; // use super::y", false),
        ("from m import x  # use super::y", false),
        ("from  .x import a", true),
        ("from\t.import a", true),
        ("use crate::{a, {b, /* self::x */ super::c}};", true),
        ("use crate::{a, /*\n, super::x\n */ b};", false),
        ("use crate::{a, /* c */super::x};", true),
        ("use/* c */super::x;", true),
        ("use super :: a::x;", true),
        ("use crate :: a::x;", false),
        ("use super;", true),
        ("import os; from . import x", true),
        ("import os; from m import x", false),
        ("from m import x; from . import y", true),
        ("import os  # ; from . import x", false),
        ("import os; x = 'from . import'", false),
    ] {
        let import = ImportLine { line: 1, text: text.into(), names: vec!["x".into()], from: None };
        assert_eq!(relative_import(&import), expected, "{text:?}");
    }
}
